use codex_utils_absolute_path::AbsolutePathBuf;
use std::path::PathBuf;

pub(super) fn resolve_paths(
    paths: Vec<PathBuf>,
    base_cwd: Option<&AbsolutePathBuf>,
) -> Result<Vec<AbsolutePathBuf>, String> {
    let paths = paths
        .into_iter()
        .map(|path| {
            if path.is_absolute() {
                AbsolutePathBuf::try_from(path)
                    .map_err(|err| format!("invalid project doc path: {err}"))
            } else {
                base_cwd
                    .map(|cwd| cwd.join(path))
                    .ok_or_else(|| "relative project doc paths require a base cwd".to_string())
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    for path in &paths {
        if !path.as_path().is_file() {
            return Err(format!(
                "project doc path is not a file: {}",
                path.display()
            ));
        }
    }
    Ok(paths)
}
