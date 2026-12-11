# 20261127 rebase follow-up

Rebase conflict resolutions were made in the worktree only. Per the standing instruction, no files were staged, no commit was made, and rebase continuation was not run.

## Conflict resolutions

- `codex-rs/app-server-protocol/schema/precomputed/app-server-exports-experimental.json.zst`: regenerated from current schema sources with the existing fixture writer through MCP; did not hand-merge compressed output.
- `codex-rs/app-server/src/config_manager.rs`: retained upstream's async config bundle refresh and previous-resolution flow under `cloud`; retained the custom no-cloud default loader. Gated `startup_probe` to `cloud` and marked the cfg-dependent `previous` parameter intentionally optional.
- `codex-rs/app-server/tests/suite/v2/selected_capability_stack.rs`: retained dynamic exec-server URL discovery and environment registration; stored the URL on the fixture and removed a stale missing listener binding.
- `codex-rs/app-server/tests/suite/v2/thread_start.rs`: kept auth-clearing behavior; cloud-only fixtures/imports remain feature-gated.
- `codex-rs/cli/src/cloud_config.rs`: kept the no-cloud default config loader and current bootstrap flow.
- `codex-rs/cli/src/doctor.rs`: retained current ConfigBuilder inputs and loader overrides while preserving the custom no-cloud loader.
- `codex-rs/cli/src/git_credential.rs`: kept the fail-closed no-managed-config behavior; removed the obsolete requirements value.
- `codex-rs/cli/src/login.rs`: kept ordinary login/logout behavior and the custom no-cloud path; did not restore cloud-config-server-specific login helpers.
- `codex-rs/cli/src/main.rs`: kept upstream `psp` handling and current loader/interactive overrides. Removed two stale `unused_mut` bindings found by the targeted CLI test.
- `codex-rs/code-mode-host/tests/grpc/process_metrics_tests.rs`: retained explicit collector-start synchronization and the production RPC deadline race; kept panic-to-Internal coverage in a separate custom test.
- `codex-rs/code-mode-runtime/src/service.rs`: retained the upstream wait/observe timeout behavior alongside the custom `ToolPreload` API.
- `codex-rs/code-mode/src/remote_session/connection.rs`: kept the deletion; the current tree has no references to this obsolete file.
- `codex-rs/core/src/session/turn.rs`: retained custom MCP completion waiting and missing response-item ID recovery using the current upstream streaming item API.
- `codex-rs/core/src/tools/code_mode/execute_handler.rs`: used the current `ToolRouter` namespace API while retaining the custom yield-time handling.
- `codex-rs/core/src/tools/handlers/unified_exec/exec_command.rs`: used the current boxed async telemetry API and kept the shell snapshot mode tag.
- `codex-rs/core/src/tools/parallel.rs`: retained the imports required by the current `ToolCallId`/`ResponseItem` APIs.
- `codex-rs/core/tests/suite/scenarios_web_search.rs`: kept the upstream standalone-search scenario. Removed the conflicting custom scenario module because it depended on `WebSearchProvider`, `CodexHarnessMetadata.model_search_state`, and `mcp_attribution`, which do not exist in the current protocol/history implementation; MCP compilation reported 36 errors for that module.
- `codex-rs/linux-sandbox/tests/suite/managed_proxy_unix_sockets_tests.rs`: kept loopback clearing for the no-TCP case and the upstream test-binary resolver.
- `codex-rs/tui/src/app/agent_picker.rs`: retained custom collaborative-history preparation/refresh and the current agent-picker event handler.
- `codex-rs/tui/src/app/sidebar_agent_status_tests.rs`: retained the bounded event-drain helper that avoids the previous recursive stack growth.
- `codex-rs/tui/src/startup_orchestration.rs`: retained the cloud resolution flow and no-cloud `None` resolution; matched the no-cloud helper signature in `tui/src/lib.rs` to the shared call sites.

## Compile follow-ups outside the unmerged paths

- `codex-rs/app-server/src/startup_config.rs`: gated config-server OAuth behind `cloud`; the no-cloud CLI path now returns a clear unsupported-feature error instead of compiling a reference to the optional `codex-cloud-config` crate.
- `codex-rs/tui/src/lib.rs`: gave the no-cloud bundle-loader fallback the same resolution parameter as the cloud implementation, matching all shared call sites.
- `codex-rs/app-server/tests/suite/v2/thread_resume.rs`: restored unconditional auth-fixture imports used by ordinary thread-resume tests; only cloud-only imports remain gated.
- `codex-rs/cli/src/main.rs`: removed two stale `unused_mut` bindings found by the targeted CLI build.

## Targeted MCP verification

- `codex-core --test all suite::scenarios::web_search::literature_search_and_open`: 1 passed.
- `codex-app-server --test all selected_capability_stack_tracks_environment_selection_and_resume`: 1 passed.
- `codex-app-server --test all thread_start_creates_thread_and_emits_started`: 1 passed.
- `codex-app-server --all-features --lib startup_config::oauth_tests::startup_gateway_oauth_cancels_pending_browser_login`: 1 passed.
- `codex-code-mode-runtime --test tool_preloads preloads_follow_the_session_and_the_current_cells_tool_binding`: 1 passed.
- `codex-tui --lib app::sidebar_subagents::status::tests::opens_agent_transcript_beside_parent_and_returns_to_chooser`: 1 passed.
- `codex-cli --lib login::tests::clears_existing_auth_before_login`: 1 passed.
- `codex-cli --bin codex tests::interactive_tui_future_stays_bounded`: 1 passed after removing the two unused `mut` bindings.
- `codex-linux-sandbox --test all managed_proxy_allow_all_unix_sockets_preserves_network_isolation`: 1 passed; MCP also built `codex-linux-sandbox` and `codex-bwrap`.
- `codex-tui --lib open_agent_picker_preserves_cached_metadata_for_replay_threads`: 1 passed.
- `codex-core --lib exec_command_telemetry_records_configured_snapshot_mode`: 4 passed.
- `codex-core --lib custom__mcp_tool_wait__overrides_requested_intermediate_yield`: 1 passed.
- `codex-code-mode-host --test grpc metrics_failures_and_deadlines_preserve_sessions_and_keepalive`: 1 passed.
- `codex-code-mode-host --test grpc custom__process_metrics__panic_is_internal_status`: 1 passed.
- Schema writer and `experimental_precomputed_exports_match_generated`: each passed through MCP earlier in this rebase turn.

No full `almost` or workspace test was run. Tests consistently emitted the existing `core/src/responses_metadata.rs:361` unused-variable warning; it is unrelated to these conflict resolutions.
