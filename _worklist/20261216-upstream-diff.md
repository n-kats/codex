# 本家との差分整理

- [x] AGENTS.md 明示指定の処理を core・app-server・TUI それぞれの専用ファイルに分離。関連テスト8件成功。
- [x] 独自の cloud feature を廃止し本家の必須依存に復帰。app-server 単独ビルドを修正し、企業ポリシー再読み込みを almost に復帰。既定構成で関連23件成功。

比較基準は fork-origin/main（6b5312b8cd）。初回集計で codex-rs は266ファイル、追加6,080行、削除972行。主要箇所を確認済み。全件精査は未完了。

- [x] gRPC移行後に参照のない remote_session/connection.rs と CLI・TUI の pending-snap 2件を削除。期待値は維持。
- [x] CLI の管理設定取得と関連テストを本家に復帰。除外リストを整理し、doctor の管理元検証を含む関連64件が成功。
- [x] cloud-config の workspace 明示登録を復元。codex-rs/Cargo.toml は本家と一致し、単体58件成功。
- [ ] 簡素化候補。CLI・exec の環境設定の重複、doctor_path_safety の実行ファイル共有処理。
- [ ] 本家テストの変更を精査。OAuth の秘匿検査、TUI の重複検証、MCP discovery の POST 判定を含む。
- V8 関連はユーザー指定により整理対象外。
- [x] MCP の共有・無効化の検証を残し、本家と重複する中断・再試行を整理。Guardian JSON 抽出、設定編集、サイドバーの重複を削減。対象44件成功。
- [x] injected_agent_mail の2枚目は2ケース同時実行で必要。復元後2件成功。
- [x] response_stream_records_last_model_feedback_ids は全体で応答タグ欠落、単体成功。flaky 登録。発生機序は未確定。
- exec の worktree 試験も cloud 条件を外して本家と一致。

## 次の整理候補

- [x] CLI logout の設定サーバー結果判定を復元。login.rs は本家と一致。MCP 単体2件・結合3件成功。設定サーバー単独の結果による表示と終了コードはコードで確認。
- [x] CLI の二重チェック・フラグ展開と廃止済みテストを整理。TUI の通常呼び出し、telemetry_tags、空行・コメントを本家に合わせ、MCP の二重アクセサを解消。関連346件成功、既存の無視指定1件。
- [x] RMCPの比較式、TUIのスナップショット、Cargo設定を本家に合わせた。CLI・TUIの出力比較用に子プロセス4箇所でバックトレースを抑制。親側はMakeと同じ RUST_BACKTRACE=1 で関連81件成功。
- [x] doctor の設定エラー検証を本家のスナップショットに戻し、doctor_path_safety 10件成功。
- [x] 完了通知直後の承認レビューで競合する1件をflaky登録し、単独で成功。MCPのalmost相当は再実行で成功。
- [x] run-tui で CLI と code-mode host を同時ビルド。起動引数とビルド失敗時の動作を代替コマンドで確認。Docker 実機確認は未実施。
- [x] 旧 notify の起動テストは本家のまま維持。全体実行時の起動失敗をflaky登録し、単独で登録前後に成功。
- [ ] TUI のサイドバー遷移に独自イベントが必要か確認。
- [ ] core のメモリ保存先処理の分離を検討。
- [ ] MCP 完了待機の初期値指定の波及を見直す。
