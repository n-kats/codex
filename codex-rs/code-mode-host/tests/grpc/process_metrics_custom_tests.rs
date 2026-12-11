#![allow(non_snake_case)]

use super::*;

#[tokio::test]
async fn custom__process_metrics__panic_is_internal_status() -> Result<()> {
    let host = codex_code_mode_host::GrpcCodeModeHost::with_process_metrics(Arc::new(|| {
        panic!("collector panic")
    }));
    let request = tonic::Request::new(grpc::GetProcessMetricsRequest {});
    let status = grpc::code_mode_host_server::CodeModeHost::get_process_metrics(&host, request)
        .await
        .unwrap_err();

    pretty_assertions::assert_eq!(status.code(), tonic::Code::Internal);
    pretty_assertions::assert_eq!(status.message(), "process metrics collector panicked");
    Ok(())
}
