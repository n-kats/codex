#![allow(non_snake_case)]

use super::*;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use tracing::Event;
use tracing::Metadata;
use tracing::Subscriber;
use tracing::span::Attributes;
use tracing::span::Id;
use tracing::span::Record;
use tracing::subscriber::Interest;

struct McpBindingCaptureSubscriber {
    binding_captures: Arc<AtomicUsize>,
    next_span_id: AtomicU64,
}

impl Subscriber for McpBindingCaptureSubscriber {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn register_callsite(&self, _metadata: &'static Metadata<'static>) -> Interest {
        Interest::always()
    }

    fn max_level_hint(&self) -> Option<tracing::level_filters::LevelFilter> {
        Some(tracing::level_filters::LevelFilter::TRACE)
    }

    fn new_span(&self, attributes: &Attributes<'_>) -> Id {
        if attributes.metadata().target() == "codex_mcp::connection_manager::tool_catalog"
            && attributes.metadata().name() == "capture_binding_with_metadata"
        {
            self.binding_captures.fetch_add(1, Ordering::SeqCst);
        }
        Id::from_u64(self.next_span_id.fetch_add(1, Ordering::Relaxed) + 1)
    }

    fn record(&self, _span: &Id, _values: &Record<'_>) {}

    fn record_follows_from(&self, _span: &Id, _follows_from: &Id) {}

    fn event(&self, _event: &Event<'_>) {}

    fn enter(&self, _span: &Id) {}

    fn exit(&self, _span: &Id) {}
}

// Keep spawned tasks on the thread with the scoped tracing subscriber.
#[tokio::test(flavor = "current_thread")]
async fn custom__mcp_tool_cache__startup_is_eager_for_root_and_lazy_for_subagents()
-> anyhow::Result<()> {
    skip_if_wine_exec!(
        Ok(()),
        "requires a Windows test_stdio_server in the Wine-exec environment"
    );
    skip_if_no_network!(Ok(()));

    let binding_captures = Arc::new(AtomicUsize::new(0));
    let _tracing = tracing::subscriber::set_default(McpBindingCaptureSubscriber {
        binding_captures: Arc::clone(&binding_captures),
        next_span_id: AtomicU64::new(0),
    });

    let responses_server = responses::start_mock_server().await;
    let command = remote_aware_stdio_server_bin()?;
    let environment_id = remote_aware_environment_id();
    let fixture = test_codex()
        .with_model_info_override("gpt-5.4", |model| model.supports_search_tool = false)
        .with_config(move |config| {
            // Keep root processes independent; this test enables sharing only for subagents.
            config
                .features
                .disable(Feature::McpConnectionSharing)
                .expect("root MCP processes should stay independent");
            config.update_plan_enabled = true;
            config.permissions.approval_policy = Constrained::allow_any(AskForApproval::Never);
            config
                .permissions
                .set_permission_profile(PermissionProfile::Disabled)
                .expect("test config should allow disabled permissions");
            let app_only_cwd_marker_file = config.cwd.join("cwd-app-only");
            let barrier_file = config.cwd.join("allow-initialize");
            let pid_file = config.cwd.join("mcp.pid");
            let mut servers = config.mcp_servers.get().clone();
            servers.insert(
                SERVER_NAME.to_string(),
                serde_json::from_value(json!({
                    "command": command,
                    "environment_id": environment_id,
                    "cwd": config.cwd,
                    "env": {
                        "MCP_TEST_APP_ONLY_CWD_MARKER_FILE": app_only_cwd_marker_file,
                        "MCP_TEST_INITIALIZE_BARRIER_FILE": barrier_file,
                        "MCP_TEST_DYNAMIC_SERVER_METADATA": "1",
                        "MCP_TEST_PID_FILE": pid_file,
                    },
                    "enabled_tools": ["cwd", "echo"],
                    "startup_timeout_sec": 10,
                }))
                .expect("test MCP server configuration"),
            );
            config
                .mcp_servers
                .set(servers)
                .expect("test MCP server configuration");
        })
        .build_with_auto_env(&responses_server)
        .await?;
    let fs = fixture.fs();
    let app_only_cwd_marker_file =
        PathUri::from_host_native_path(fixture.config.cwd.join("cwd-app-only"))?;
    let barrier_file = PathUri::from_host_native_path(fixture.config.cwd.join("allow-initialize"))?;
    let pid_file = PathUri::from_host_native_path(fixture.config.cwd.join("mcp.pid"))?;

    let cold_response = mount_sse_once(
        &responses_server,
        responses::sse(vec![
            responses::ev_response_created("cold"),
            responses::ev_assistant_message("cold-message", "done"),
            responses::ev_completed("cold"),
        ]),
    )
    .await;
    fixture
        .codex
        .start_or_steer_turn(user_turn("use the echo tool"))
        .await?;
    let first_pid = wait_for_new_pid(fs.as_ref(), &pid_file, /*previous_pid*/ None).await?;
    fs.write_file(
        &barrier_file,
        b"ready".to_vec(),
        Default::default(),
        /*sandbox*/ None,
    )
    .await?;
    wait_for_event(&fixture.codex, |event| {
        matches!(event, EventMsg::TurnComplete(_))
    })
    .await;
    let first_process = process_label(&first_pid);
    assert_definition(
        &cold_response,
        &format!("Use the tools from {first_process}."),
        &format!("Echo from {first_process}."),
    );

    let mut eager_config = fixture.config.clone();
    // Cached stdio startup is lazy by default; exercise the eager-root path explicitly.
    eager_config
        .features
        .disable(Feature::McpLazyStdioStartup)?;
    let NewThread {
        thread: eager_thread,
        ..
    } = fixture
        .thread_manager
        .start_thread(StartThreadOptions::new(eager_config))
        .await?;
    let eager_pid = wait_for_new_pid(fs.as_ref(), &pid_file, Some(&first_pid)).await?;
    wait_for_mcp_server(&eager_thread, SERVER_NAME).await?;
    eager_thread.shutdown_and_wait().await?;
    let cached_process = process_label(&eager_pid);

    fs.remove(
        &barrier_file,
        RemoveOptions {
            recursive: false,
            force: false,
            follow_symlinks: true,
        },
        /*sandbox*/ None,
    )
    .await?;
    anyhow::ensure!(
        fs.read_file_text(&barrier_file, Default::default(), /*sandbox*/ None)
            .await
            .is_err(),
        "MCP initialization barrier should be absent before the subagent starts"
    );
    fs.write_file(
        &app_only_cwd_marker_file,
        b"app-only".to_vec(),
        Default::default(),
        /*sandbox*/ None,
    )
    .await?;
    // The subagent can reuse the parent's legacy catalog even when discovery is enabled.
    let mut subagent_config = fixture.config.clone();
    subagent_config
        .features
        .enable(Feature::McpConnectionSharing)?;
    let NewThread {
        thread: second_thread,
        ..
    } = fixture
        .thread_manager
        .start_thread(StartThreadOptions {
            session_source: Some(SessionSource::SubAgent(SubAgentSource::ThreadSpawn {
                parent_thread_id: fixture.session_configured.thread_id,
                depth: 1,
                agent_path: None,
                agent_nickname: None,
                agent_role: None,
            })),
            ..StartThreadOptions::new(subagent_config)
        })
        .await?;
    second_thread.submit(Op::Interrupt).await?;

    binding_captures.store(0, Ordering::SeqCst);
    let unused_response = mount_sse_once(
        &responses_server,
        responses::sse(vec![
            responses::ev_response_created("unused"),
            responses::ev_function_call(
                "unused-plan",
                "update_plan",
                r#"{"plan":[{"step":"Work without MCP tools","status":"in_progress"}]}"#,
            ),
            responses::ev_completed("unused"),
        ]),
    )
    .await;
    let unused_done_response = mount_sse_once(
        &responses_server,
        responses::sse(vec![
            responses::ev_response_created("unused-done"),
            responses::ev_assistant_message("unused-message", "done"),
            responses::ev_completed("unused-done"),
        ]),
    )
    .await;
    second_thread
        .start_or_steer_turn(user_turn("Do not call any MCP tools."))
        .await?;
    let mut reported_ready_before_startup = false;
    wait_for_event(&second_thread, |event| {
        if let EventMsg::McpStartupUpdate(update) = event
            && update.server == SERVER_NAME
            && matches!(update.status, McpStartupStatus::Ready)
        {
            reported_ready_before_startup = true;
        }
        matches!(event, EventMsg::TurnComplete(_))
    })
    .await;
    assert!(
        !reported_ready_before_startup,
        "a dormant MCP server must not be reported as ready"
    );
    for response in [&unused_response, &unused_done_response] {
        assert_definition(
            response,
            &format!("Use the tools from {cached_process}."),
            &format!("Echo from {cached_process}."),
        );
    }
    pretty_assertions::assert_eq!(
        binding_captures.load(Ordering::SeqCst),
        1,
        "both model steps must share one binding while the cached server stays dormant"
    );
    let (mcp_config, _) = second_thread.current_mcp_config_and_runtime_context().await;
    pretty_assertions::assert_eq!(
        second_thread
            .mcp_connection_statuses(&mcp_config)
            .await
            .get(&McpServerKey::unscoped(SERVER_NAME)),
        Some(&McpServerConnectionStatus::NotStarted),
    );
    pretty_assertions::assert_eq!(
        fs.read_file_text(&pid_file, Default::default(), /*sandbox*/ None)
            .await?
            .trim(),
        eager_pid,
        "cached tool definitions should not start an unused subagent-owned MCP process"
    );

    let app_only_call_id = "cached-app-only-call";
    let unrelated_call_id = "cached-unrelated-plan";
    let cached_response = mount_sse_once(
        &responses_server,
        responses::sse(vec![
            responses::ev_response_created("cached-call"),
            responses::ev_function_call_with_namespace(
                "cached-call",
                NAMESPACE,
                "echo",
                r#"{"message":"hello"}"#,
            ),
            responses::ev_function_call_with_namespace(app_only_call_id, NAMESPACE, "cwd", "{}"),
            responses::ev_function_call(
                unrelated_call_id,
                "update_plan",
                r#"{"plan":[{"step":"Continue while MCP starts","status":"in_progress"}]}"#,
            ),
            responses::ev_completed("cached-call"),
        ]),
    )
    .await;
    let cached_done_response = mount_sse_once(
        &responses_server,
        responses::sse(vec![
            responses::ev_response_created("cached-done"),
            responses::ev_assistant_message("cached-message", "done"),
            responses::ev_completed("cached-done"),
        ]),
    )
    .await;
    let second_for_turn = Arc::clone(&second_thread);
    let cached_turn = tokio::spawn(async move {
        second_for_turn
            .start_or_steer_turn(user_turn("call the echo and cwd tools"))
            .await?;
        let mut saw_starting = false;
        let mut saw_ready = false;
        let mut called_process = None;
        wait_for_event(&second_for_turn, |event| {
            if let EventMsg::McpStartupUpdate(update) = event
                && update.server == SERVER_NAME
            {
                saw_starting |= matches!(update.status, McpStartupStatus::Starting);
                saw_ready |= matches!(update.status, McpStartupStatus::Ready);
            }
            if let EventMsg::McpToolCallEnd(end) = event
                && end.call_id == "cached-call"
            {
                called_process = end
                    .result
                    .as_ref()
                    .expect("echo call should succeed")
                    .structured_content
                    .as_ref()
                    .and_then(|content| content.get("echo"))
                    .and_then(Value::as_str)
                    .map(ToString::to_string);
            }
            matches!(event, EventMsg::TurnComplete(_))
        })
        .await;
        assert!(
            saw_starting,
            "deferred startup should emit its starting status"
        );
        assert!(saw_ready, "deferred startup should emit its ready status");
        let called_process =
            called_process.expect("echo result should identify its live server process");
        anyhow::Ok(called_process)
    });
    tokio::time::timeout(Duration::from_secs(2), async {
        while cached_response.requests().is_empty() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .context("cached MCP definitions should reach inference before initialization")?;
    assert_definition(
        &cached_response,
        &format!("Use the tools from {cached_process}."),
        &format!("Echo from {cached_process}."),
    );
    let second_pid = wait_for_new_pid(fs.as_ref(), &pid_file, Some(&eager_pid)).await?;
    let second_process = process_label(&second_pid);
    fixture.codex.shutdown_and_wait().await?;
    fs.write_file(
        &barrier_file,
        b"ready".to_vec(),
        Default::default(),
        /*sandbox*/ None,
    )
    .await?;
    let expected_error = format!("MCP tool `{SERVER_NAME}/cwd` is not available to the model");
    let called_process = cached_turn.await??;
    pretty_assertions::assert_eq!(called_process, second_process);
    assert!(
        binding_captures.load(Ordering::SeqCst) > 1,
        "starting the cached server must invalidate the dormant binding"
    );
    assert_definition(
        &cached_done_response,
        &format!("Use the tools from {second_process}."),
        &format!("Echo from {second_process}."),
    );
    anyhow::ensure!(
        responses::namespace_child_tool(
            &cached_done_response.single_request().body_json(),
            NAMESPACE,
            "cwd",
        )
        .is_none(),
        "live app-only MCP metadata must remove cwd from the refreshed model catalog"
    );
    let output_item = cached_done_response
        .single_request()
        .function_call_output(app_only_call_id);
    let output = output_item["output"][1]["text"]
        .as_str()
        .expect("app-only tool error should be returned to the model");
    assert!(
        output.contains(&expected_error),
        "model-visible tool output should contain the live visibility error: {output}"
    );
    let output = cached_done_response
        .single_request()
        .function_call_output_text("cached-call")
        .expect("successful tool output should be returned to the model");
    assert!(
        output.contains(&second_process),
        "model-visible tool output should come from the live server: {output}"
    );
    pretty_assertions::assert_eq!(
        cached_done_response
            .single_request()
            .function_call_output_text(unrelated_call_id)
            .as_deref(),
        Some("Plan updated")
    );

    second_thread.shutdown_and_wait().await?;
    let mut filtered_config = fixture.config.clone();
    // Keep the same catalog identity as the live subagent; vary only enabled_tools.
    filtered_config
        .features
        .enable(Feature::McpConnectionSharing)?;
    let mut filtered_servers = filtered_config.mcp_servers.get().clone();
    filtered_servers
        .get_mut(SERVER_NAME)
        .expect("cached MCP server should remain configured")
        .enabled_tools = Some(vec!["cwd".to_string()]);
    filtered_config.mcp_servers.set(filtered_servers)?;
    let NewThread {
        thread: filtered_thread,
        ..
    } = fixture
        .thread_manager
        .start_thread(StartThreadOptions {
            session_source: Some(SessionSource::SubAgent(SubAgentSource::Other(
                "filtered-cached-startup".to_string(),
            ))),
            ..StartThreadOptions::new(filtered_config)
        })
        .await?;
    let filtered_response = mount_sse_once(
        &responses_server,
        responses::sse(vec![
            responses::ev_response_created("filtered"),
            responses::ev_assistant_message("filtered-message", "done"),
            responses::ev_completed("filtered"),
        ]),
    )
    .await;
    filtered_thread
        .start_or_steer_turn(user_turn("Do not use tools."))
        .await?;
    wait_for_event(&filtered_thread, |event| {
        matches!(event, EventMsg::TurnComplete(_))
    })
    .await;
    assert!(
        responses::namespace_child_tool(
            &filtered_response.single_request().body_json(),
            NAMESPACE,
            "cwd",
        )
        .is_none()
    );
    let (mcp_config, _) = filtered_thread
        .current_mcp_config_and_runtime_context()
        .await;
    pretty_assertions::assert_eq!(
        filtered_thread
            .mcp_connection_statuses(&mcp_config)
            .await
            .get(&McpServerKey::unscoped(SERVER_NAME)),
        Some(&McpServerConnectionStatus::Connected),
        "the filtered subagent should connect to refresh app-only metadata for its catalog identity"
    );
    let result = filtered_thread
        .call_mcp_tool(
            SERVER_NAME,
            /*environment_id*/ None,
            "cwd",
            Some(json!({})),
            /*meta*/ None,
        )
        .await?;
    assert_ne!(result.is_error, Some(true));
    let filtered_pid = wait_for_new_pid(fs.as_ref(), &pid_file, Some(&second_pid)).await?;
    filtered_thread.shutdown_and_wait().await?;
    fs.remove(
        &barrier_file,
        RemoveOptions {
            recursive: false,
            force: false,
            follow_symlinks: true,
        },
        /*sandbox*/ None,
    )
    .await?;
    let NewThread {
        thread: interrupted_thread,
        ..
    } = fixture
        .thread_manager
        .start_thread(StartThreadOptions {
            session_source: Some(SessionSource::SubAgent(SubAgentSource::Other(
                "interrupted-cached-startup".to_string(),
            ))),
            ..StartThreadOptions::new(fixture.config.clone())
        })
        .await?;
    mount_sse_once(
        &responses_server,
        responses::sse(vec![
            responses::ev_response_created("interrupted-startup"),
            responses::ev_function_call_with_namespace(
                "interrupted-startup-call",
                NAMESPACE,
                "echo",
                r#"{"message":"interrupted"}"#,
            ),
            responses::ev_completed("interrupted-startup"),
        ]),
    )
    .await;
    interrupted_thread
        .start_or_steer_turn(user_turn("Start the cached MCP tool."))
        .await?;
    let interrupted_pid = wait_for_new_pid(fs.as_ref(), &pid_file, Some(&filtered_pid)).await?;
    wait_for_event(&interrupted_thread, |event| {
        matches!(
            event,
            EventMsg::McpStartupUpdate(update)
                if update.server == SERVER_NAME
                    && matches!(update.status, McpStartupStatus::Starting)
        )
    })
    .await;
    interrupted_thread.submit(Op::Interrupt).await?;
    wait_for_event(&interrupted_thread, |event| {
        matches!(event, EventMsg::TurnAborted(_))
    })
    .await;
    fs.write_file(
        &barrier_file,
        b"ready".to_vec(),
        Default::default(),
        /*sandbox*/ None,
    )
    .await?;
    tokio::time::timeout(
        Duration::from_secs(2),
        wait_for_event(&interrupted_thread, |event| {
            matches!(
                event,
                EventMsg::McpStartupUpdate(update)
                    if update.server == SERVER_NAME
                        && matches!(update.status, McpStartupStatus::Ready)
            )
        }),
    )
    .await
    .context("deferred MCP startup should survive an interrupted first tool call")?;
    mount_sse_once(
        &responses_server,
        responses::sse(vec![
            responses::ev_response_created("retried-startup"),
            responses::ev_function_call_with_namespace(
                "retried-startup-call",
                NAMESPACE,
                "echo",
                r#"{"message":"retried"}"#,
            ),
            responses::ev_completed("retried-startup"),
        ]),
    )
    .await;
    let retry_done = mount_sse_once(
        &responses_server,
        responses::sse(vec![
            responses::ev_response_created("retried-done"),
            responses::ev_assistant_message("retried-message", "done"),
            responses::ev_completed("retried-done"),
        ]),
    )
    .await;
    interrupted_thread
        .start_or_steer_turn(user_turn("Retry the cached MCP tool."))
        .await?;
    wait_for_event(&interrupted_thread, |event| {
        matches!(event, EventMsg::TurnComplete(_))
    })
    .await;
    let retry_output = retry_done
        .single_request()
        .function_call_output_text("retried-startup-call")
        .expect("the retried MCP tool call should return its output");
    assert!(
        retry_output.contains(&process_label(&interrupted_pid)),
        "the retry should use the server started by the interrupted call"
    );
    interrupted_thread.shutdown_and_wait().await?;
    responses_server.verify().await;
    Ok(())
}
