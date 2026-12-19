# 2026-12-18 リベース確認
- [x] fork-origin/main 0fc835be7b との競合9件を作業ツリーで解消し、リベース前の差分と比較
- [x] CLI・exec・ターン・サンドボックス・TUI・プロトコルの関連テスト
- [ ] 認証情報のパスと標準入力のマスク検証は新規procfsをマウントできる環境で確認。Dockerでは単体でも拒否されるためalmostから除外。
- [x] MCP almost 相当は28,185件成功、失敗0件、ignored 63件。ログは `_tmp/almost_test_result.txt`。

## 競合箇所の確認

| 維持した動作 | 実装（codex-rs 配下） | 確認したテスト |
|---|---|---|
| 設定の指定・分離 | cli/src/main.rs:2221、exec/src/lib.rs:306 | cli/src/custom_tests.rs:69、exec/src/cli_tests.rs:134 |
| プロジェクト文書の指定 | app-server-protocol/src/protocol/v2/thread.rs:331 | app-server-protocol/src/schema_fixtures_tests.rs:68 |
| MCP完了待機 | core/src/session/turn.rs:3706 | core/src/tools/code_mode/execute_handler_custom_tests.rs:6 |
| ディスクリプタ経由の読み取り制限 | linux-sandbox/src/bwrap.rs:1101 | exec-server/tests/exec_process/shell_snapshot.rs:103 |
| 親の差し替え時のマスク再確認 | linux-sandbox/src/helper_mounts.rs:199 | exec-server/tests/file_system/shared.rs:1607 |
| TUIの子プロセス環境 | tui/tests/suite/focus_palette.rs:540 | suite::focus_palette 37件 |

ステージングとリベース続行は未実施。コミット後の range-diff は未確認。
