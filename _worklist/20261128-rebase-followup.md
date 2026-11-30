# 20261128 rebase follow-up

- 目的: 再リベース後のコンフリクトを解消し、カスタム挙動を保つ。add/commit はしない。
- 状況: `config_server_settings_recover_after_discovery_failure` が失敗。`thread/start` の Guardian 読込エラーが期待する OAuth discovery エラーを隠している。
- 対応: app-server の cloud feature は custom の意図どおり任意のままにし、cloud 専用の config-server テスト群を feature 有効時だけ実行する。
- 確認: MCP の単体実行で cloud feature 有効時に該当テストは成功（1 passed）。
- 追加対応: fuzzy-file-search の初期化を共通の60秒期限に合わせ、読み取り期限は維持。関連テスト群は12/12成功。
- 追加対応: custom mcp_tool_cache の root 基準設定で接続共有を無効化（subagent では明示的に有効化）。該当単体テストは成功。
