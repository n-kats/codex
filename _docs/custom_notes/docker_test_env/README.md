# docker_test_env

## 目的

- ビルド/テストをホスト環境から切り離し、再現性のある Docker 環境で実行する。

## 変更内容（何がどう変わるか）

- Make と開発用 MCP は Rust のテストバイナリごとに同時実行数を既定で8にする。並列実行時の負荷を抑えるためで、ビルドは従来どおり4並列。Make では `make RUST_TEST_THREADS=4 almost` のように変更できる。
- `Makefile` のビルド/テスト/整形/検証/insta 系ターゲットは Docker で実行される。
- `docker/Dockerfile` で Ubuntu 26.04 ベースのビルド環境を作る。
- Docker イメージには `ripgrep`、`jq`、`fd-find` を入れて、`rg` 前提の確認や検索、JSON の目視確認、ファイル探索をコンテナ内でもそのまま使えるようにした。
- ランナーは `scripts/docker_run.sh` で、`bash scripts/docker_run.sh "<command>"` で実行する。

## 対象範囲（非対象も）

- 対象: `Makefile` の build/test/lint/fmt/verify/insta/run-tui など。
- 非対象: Docker を使わないローカル実行（必要なら直接 `cargo ...` を使う）。

## 注意点（環境差・既知の制約）

- Docker イメージは `make docker-build` で作成する。
- `scripts/docker_run.sh` は `bash` 経由で実行するため、実行権限は不要。
- コンテナ内の実行ユーザーは `ubuntu`（ベースイメージの標準ユーザー）。
- `scripts/docker_run.sh` は `--security-opt seccomp=unconfined` と `--security-opt apparmor=unconfined` を付けて、bwrap / user namespace 系の検証を通しやすくしている。
- `CODEX_DOCKER_IMAGE_NAME` / `CODEX_DOCKER_PLATFORM` / `CODEX_DOCKER_CACHE_DIR` を必要に応じて設定する。
- `.env` に `CODEX_DOCKER_TARGET_DIR` を設定すると、`target` を別ストレージに分離できる。
- `scripts/docker_run.sh` はリポジトリ直下の `.env` を host 側で `source` する。
- キャッシュは `/_cache/docker` 以下に保存される（`CARGO_HOME`/`RUSTUP_HOME`/`HOME` を分離）。
- `codex-rs/exec-server/tests` は `dotslash` を使ってテスト用 bash を用意するため、Docker イメージに `dotslash` を含めている。
- `codex-rs/linux-sandbox` / `codex-rs/core` の bwrap 系テストがコンテナ内でも前提を満たせるように、Docker イメージに `bubblewrap` を含めている。
- `codex-rs/exec` / `codex-rs/linux-sandbox` の一部テストは `python3` コマンドを使うため、Docker イメージに `python3` を含めている。
- `codex-rs/voice-host` の Linux ビルドと `glib-sys`／GStreamer の pkg-config 解決に必要な `libasound2-dev`、`libglib2.0-dev`、`libgstreamer1.0-dev`、`libgstreamer-plugins-base1.0-dev` を含めている。音声の実体テストが使う `opus`／audio 系と `rtpjitterbuffer`／RTP 系の runtime plugin も `gstreamer1.0-plugins-base`、`gstreamer1.0-plugins-good` で同梱する。
- `test-all` / `test-almost` / `test-custom` は、明示的な `make build-v8-test-assets` で `_tmp/assets` に生成した V8 sandbox pair をchecksum検証して使う。この準備は `docker/Dockerfile` の Bazelisk を使って標準Docker runner内で実行し、ホストへのBazel導入は不要。フルBazel生成は長時間になりうるためCargoテストの自動前提にしない。MCP workspace Cargo tests の前にもpairの準備が必要。`release` の package build は引き続き公開済みCodex資産を使う。`test-almost` と MCP workspace tests は `codex-v8-poc/sandbox` も有効にし、テスト crate の feature をリンクするsandbox資産に合わせる。ほかの直接 `cargo` 実行は `v8` crate の既定経路を使う。
- `test-almost` は Cargo の timings 設定とテスト開始・終了時刻を `_tmp/almost_test_result.txt` に記録する。Cargo timings レポートは、Docker runnerが指定するtargetキャッシュ配下に生成される。
- `run_test_logged` は実行コマンドをシェルクォートした単一引数として渡し、リポジトリ内にコマンド受け渡し用の一時ファイルを生成しない。
- `scripts/docker_run.sh` は Docker 実行前に、bind mount する `cargo` / `rustup` / `home` / `target` ディレクトリがコンテナ内 `ubuntu` ユーザーで書けるかを確認し、必要なら root で `chown` / `chmod` して補正する。
- ランナーが起動する各コンテナには一意な名前を付け、終了時に `docker rm -f` する。非 TTY の `make` 実行で Ctrl+C を受けたとき Docker クライアントだけが終了しても、テスト用コンテナを残さないため。SIGKILL やホスト停止では終了 trap が動かない。
- `scripts/run_logged.sh` 経由の build/test/fmt/release コマンドは stdin を閉じて実行し、`scripts/docker_run.sh` も非対話時には `-t` を付けない。これにより TUI の snapshot テストが実端末の色深度・alternate screen・入力待ちに依存しない。`run-tui` など `run_docker` を直接使う対話実行は、端末から起動した場合だけ `-i -t` を維持する。
- `Makefile` の `_tmp` はテスト結果ログ専用にし、処理ごとの使い捨て作業領域は `mktemp -d` などの OS 一時ディレクトリを使って終了時に削除する。

## 動作確認手順（手動・テスト・スナップショット）

```sh
make docker-build
make fmt
make test-core
```

Ctrl+C による後始末は、手元環境で `bash scripts/docker_run.sh 'sleep 600'` を起動して中断し、`docker ps -a --filter name=codex-dev-` に該当コンテナが残らないことを確認する。

## つまずきと対処（警告や失敗の修正）

- `docker run` でイメージが見つからない: `make docker-build` を先に実行する。
- `src_binding_ptrcomp_sandbox_release_*.rs` の公開URLが404になる: Make/MCP の workspace Cargo tests は公開URLに依存せず、`make build-v8-test-assets` がDocker内で生成する現在の Bazel pair を使う。Docker image を更新する場合は `docker/Dockerfile` にBazeliskが含まれることを確認する。
- 依存キャッシュが壊れた: `_cache/docker` を削除して再実行する。
- `_cache/docker/target` などが `root:root` になって `Permission denied` になる: `make` 実行時に `scripts/docker_run.sh` が自動補正する。Docker 自体が使えない場合は手元で owner / mode を確認する。
- TUI の snapshot が一斉に `Color::Rgb(99, 168, 248)` と `Color::Reset` の差分になったり、`?1049h` などの端末制御列がテストログに混ざったりする: logged target が実端末を継承していないことを確認する。`run_logged.sh` の stdin 閉鎖と `docker_run.sh` の非対話時 `-t` 無しを維持し、snapshot を一括採用したりテストを skip したりしない。
- `make all` の `codex-linux-sandbox` テスト群で `1 passed; 17 failed` になり、`landlock` / `managed_proxy` がまとめて落ちる:
  - 症状:
    - `suite::landlock::test_root_read` / `suite::landlock::test_no_new_privs_is_enabled` / `suite::managed_proxy::*` などが一斉に失敗する。
    - ログは `expected sandbox denied error, got: Err(Io(Os { code: 2, kind: NotFound, message: "No such file or directory" }))` や `sandbox command should execute: No such file or directory (os error 2)` になる。
  - 切り分け:
    - これは `Permission denied` ではなく、`codex-linux-sandbox` のテストが補助バイナリ解決に失敗している可能性が高い。
    - MCP の `run_make_all_equivalent` が同時期に成功していても、「MCP がテストを skip した」とは限らない。実際には `run_cargo_test_selected(..., exact=true)` で `suite::landlock::test_root_read` と `suite::managed_proxy::managed_proxy_mode_routes_through_bridge_and_blocks_direct_egress` を個別実行して通している。
    - したがって、`make` と MCP の差はネットワーク制限や skip ではなく、テスト実行時の `codex-linux-sandbox` バイナリ解決経路や配置差を疑う。
  - 対処:
    - Docker 側では `python3` を追加して、`codex-rs/exec` / `codex-rs/linux-sandbox` の Python 依存テスト前提を満たす。
    - bwrap が見つからない / `bubblewrap` 系前提不足で落ちる場合は、Docker イメージに `bubblewrap` が入っているか確認する。
    - ただし `landlock` / `managed_proxy` の一斉失敗の本命は Docker イメージ不足ではない。`codex-rs/linux-sandbox/tests/suite/` 側で `codex-linux-sandbox` の解決方法を補強する。
    - 方針としては product code ではなく test code のみを最小変更し、`env!("CARGO_BIN_EXE_...")` 固定参照だけに依存しないようにする。
  - rebase 観点:
    - `codex-rs/linux-sandbox/tests/suite/*.rs` は upstream の通常テストなので、ここへの変更は将来コンフリクトしうる。
    - ただし `Cargo.toml` へ追加依存を入れるより、テスト側の局所修正だけで閉じる方が差分は小さく、rebase 影響も比較的限定的。

## 関連ファイル一覧

- `docker/Dockerfile`
- `scripts/docker_run.sh`
- `Makefile`
- `codex-rs/linux-sandbox/tests/suite/mod.rs`
- `codex-rs/linux-sandbox/tests/suite/landlock.rs`
- `codex-rs/linux-sandbox/tests/suite/managed_proxy.rs`
- `.env` は `bash` で読み込まれるため、シェル形式の `KEY=VALUE` を使う。
- `CODEX_DOCKER_TARGET_DIR` はホスト側のパスを指定する（相対パスはリポジトリ直下基準）。
- MCP compose では、コンテナ内の `CARGO_TARGET_DIR` はデフォルトで `/tmp/codex-target` を使う（必要なら `CODEX_DOCKER_TARGET_DIR_IN_CONTAINER` で変更）。
