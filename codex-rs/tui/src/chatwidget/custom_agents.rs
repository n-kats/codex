use super::AppCommand;
use super::ChatWidget;

pub(super) const CUSTOM_AGENTS_USAGE: &str = "Usage: /custom-agents <path> [path...] | clear";

impl ChatWidget {
    pub(super) fn apply_custom_agents_command(&mut self, trimmed: &str) {
        let normalized = trimmed.to_ascii_lowercase();
        let project_doc_paths = if matches!(
            normalized.as_str(),
            "clear" | "off" | "none" | "auto" | "default"
        ) {
            Vec::new()
        } else {
            let base_cwd = self.current_cwd.to_path_buf();
            let mut paths = Vec::new();
            for raw_path in trimmed.split_whitespace() {
                let candidate = std::path::PathBuf::from(raw_path);
                let path = if candidate.is_absolute() {
                    candidate
                } else {
                    base_cwd.join(candidate)
                };
                if !path.exists() {
                    self.add_error_message(format!(
                        "`/custom-agents` path does not exist: {}",
                        path.display()
                    ));
                    return;
                }
                if !path.is_file() {
                    self.add_error_message(format!(
                        "`/custom-agents` path is not a file: {}",
                        path.display()
                    ));
                    return;
                }
                match path.canonicalize() {
                    Ok(path) => paths.push(path),
                    Err(err) => {
                        self.add_error_message(format!(
                            "Failed to resolve `/custom-agents` path {}: {err}",
                            path.display()
                        ));
                        return;
                    }
                }
            }
            if paths.is_empty() {
                self.add_error_message(CUSTOM_AGENTS_USAGE.to_string());
                return;
            }
            paths
        };

        let message = if project_doc_paths.is_empty() {
            "`/custom-agents` restored automatic AGENTS.md discovery.".to_string()
        } else {
            let joined = project_doc_paths
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ");
            format!("`/custom-agents` applied: {joined}")
        };
        self.submit_op(AppCommand::OverrideTurnContext {
            cwd: None,
            approval_policy: None,
            approvals_reviewer: None,
            permission_profile: None,
            active_permission_profile: None,
            model: None,
            effort: None,
            summary: None,
            service_tier: None,
            collaboration_mode: None,
            project_doc_paths: Some(project_doc_paths),
        });
        self.add_info_message(message, /*hint*/ None);
    }
}
