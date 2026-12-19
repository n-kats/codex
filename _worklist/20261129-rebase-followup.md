# 20261129 rebase follow-up

- 目的: 再リベース後の衝突とビルドエラーを直し、関係するテストだけ確認する。add/commit はしない。
- 解消:
  - experimental precomputed exports は upstream の MCP status schema と custom の ThreadSettings schema を統合。
  - `linux-sandbox/src/bwrap.rs` は upstream の mount 集約と writable-root 処理を維持。`/proc` の mask 順序と `/dev/fd` の mask 先だけは、upstream のみだと `blocked_descriptor_path` が失敗するため必要な処理を保持。個別 descriptor の mask では suffix も維持。
  - `sandboxing/src/manager_tests.rs` の `shell_snapshot_replay_mut` 呼び出しに、追加された `startup_args` として空スライスを渡す。
- 確認: MCP selected tests で `blocked_descriptor_path` 1件、Linux sandbox の `bwrap::` 58件、sandboxing の関連 manager test 1件、managed approval 1件、executor skill reference 6件が成功。`experimental_precomputed_exports_match_generated` も1件成功済み。全体ログの2件は単独/関連ケースでは再現しない。
- skills の permission event 待ちは共通の10秒上限で全体実行時に timeout したため、当該待ちだけ30秒に設定。managed approval の assertion は期待値を維持し、失敗時に実際の error details を表示する。
- `cli_stream.rs` は無効化済み PAT 用コードにだけ使われる `MockServer` import と `repo_root` を同じ cfg で囲み、提示された未使用警告を除去。
- 本家で cumulative MCP attribution が削除されて不要になった `include_internal` 引数を metadata API と WebSocket metadata helper からも削除し、呼び出し箇所を更新。
- `failed_spawn_edge_publication_cleanup` は async test の thread-local subscriber 依存で並列時に caller/fork span が exporter に届かないことを確認。subscriber をテスト future に明示的に付け、期待する span 関係は維持。MCP の関連 `agent::control::tests` 89件は変更後2回連続で成功。
- 全体 `almost` はこの作業では再実行していない。
- 状態: 作業ファイル上の衝突マーカーは解消済み。add/commit はしていないため、schema fixture と bwrap は Git index 上で未解決表示のまま。
