# 2026-12-15 rebase follow-up

- Goal: resolve the current upstream rebase conflicts while preserving upstream behavior and required custom behavior; continue until the requested `almost` equivalent passes.
- Constraints: do not inspect `_notes/deconflict/` per user instruction; do not stage, commit, or continue the rebase; use MCP for build/test/format checks; inspect only relevant conflict hunks.
- Current rebase applies custom commit `99652fe0b242e71cb0e4f77132960f7793fa8b49`; unresolved paths include V8 packaging/configuration, app-server, core, rmcp-client, and TUI.
- Resolved the worktree conflict hunks while retaining upstream API changes and custom behavior. The index still records unmerged files because staging was not requested.
- `app-server/src/startup_config.rs`: preserve the upstream `Result<ConfigManager, JSONRPCErrorError>` through `oauth::serve`; extracting it with `?` caused a type mismatch and would bypass the OAuth RPC error path. Keep the custom no-cloud error response.
- `tui/src/app/tests.rs`: keep upstream's `F5+g` cancellation path and custom archive warning snapshot. Extract the warning from the left pane, where the dialog is rendered, and snapshot the actual warning text. The test sets `list.accept = F5+g`, so Enter is not a valid selection key there.
- Focused MCP checks passed: protocol generated fixture (1); app-server `suite::v2::thread_resume` (101); core metadata boundary and two deferred-tool planning tests (3); correlated MCP discovery fallback (1); saved side-chat archive flow (1).
- The first two MCP `almost` attempts passed `cargo +nightly fmt` and the Linux sandbox/bundled-bwrap build, then failed while compiling test binaries with `rust-lld` Bus errors and `No space left on device` in the Cargo target cache.
- A third `almost` attempt reached test execution and failed one `codex-cli` `doctor_path_safety` test when `Fixture::new` could not create a temporary file (`No space left on device`). The other recorded test groups passed.
- MCP exact rerun of `interactive_tmux_startup_does_not_execute_workspace_helpers` passed (1/1). No code change or flaky-list entry was made because the failure was storage exhaustion, not a behavior/timing failure.
- The next MCP `almost` run completed more of the workspace but `codex-rmcp-client --lib` failed three error-redaction tests. Their broad `contains("private")` check matched `anyhow::__private::format_err` in Debug backtraces with `RUST_BACKTRACE=1`, a false positive unrelated to leaked URLs.
- Updated those tests to check the actual sensitive URL fragments/metadata values. MCP ran the whole `perform_oauth_login::tests::` group: 23 passed, 0 failed.
- `doctor_path_safety::Fixture::new` copied the full CLI executable into every parallel fixture. Reworked the fixture to share one standalone copy while any fixture is alive, preserving the copy-away-from-target ETXTBSY protection and cleaning the shared temp directory after the final fixture drops.
- MCP ran the whole `doctor_path_safety` integration target (10 tests): 10 passed, 0 failed. This addresses the full-run `No space left on device` failures during repeated executable copies without skipping or serializing tests.
- The latest `almost` reached `codex-tui --lib` and failed because inline Insta snapshots in `exercise_cloud_navigation` are reached by two tests; Insta rejects duplicate call-site assertions unless wrapped in `allow_duplicates!`.
- Wrapped the four snapshots in that shared helper. MCP ran the archived case alone (1 passed) and both `cloud_rows` cases together (2 passed).
- Final MCP `almost` equivalent completed successfully (exit code 0); it ran `cargo +nightly fmt` and the configured `test-almost` suite. No staging or commit was performed.
