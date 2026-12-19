use codex_utils_absolute_path::AbsolutePathBuf;
use std::path::PathBuf;

pub(in crate::config) fn resolve_project_doc_paths(
    paths: &[PathBuf],
    cwd: &AbsolutePathBuf,
) -> std::io::Result<Vec<AbsolutePathBuf>> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }

    paths
        .iter()
        .map(|path| {
            if path.is_absolute() {
                AbsolutePathBuf::try_from(path.clone())
            } else {
                AbsolutePathBuf::try_from(cwd.as_path().join(path))
            }
        })
        .collect()
}
