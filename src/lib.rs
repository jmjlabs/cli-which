use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(feature = "wasm")]
pub mod wasm;

/// Checks whether a filesystem path is a regular executable file.
pub fn is_executable(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// Resolves one command name against an explicit PATH value.
pub fn resolve_in_path(command: &str, path_env: &str, find_all: bool) -> Vec<PathBuf> {
    if command.is_empty() {
        return Vec::new();
    }

    // If command contains a path separator, test it directly instead of searching PATH.
    if command.contains(std::path::MAIN_SEPARATOR) || command.contains('/') {
        let p = PathBuf::from(command);
        return if is_executable(&p) {
            vec![p]
        } else {
            Vec::new()
        };
    }

    let mut matches = Vec::new();
    for dir in env::split_paths(path_env) {
        if dir.as_os_str().is_empty() {
            continue;
        }
        let candidate = dir.join(command);
        if is_executable(&candidate) {
            matches.push(candidate);
            if !find_all {
                break;
            }
        }
    }
    matches
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn resolves_first_and_all_executables_in_path() {
        let d1 = tempdir().unwrap();
        let d2 = tempdir().unwrap();
        let bin1 = d1.path().join("mytool");
        let bin2 = d2.path().join("mytool");
        fs::write(&bin1, "#!/bin/sh\n").unwrap();
        fs::write(&bin2, "#!/bin/sh\n").unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&bin1, fs::Permissions::from_mode(0o755)).unwrap();
            fs::set_permissions(&bin2, fs::Permissions::from_mode(0o755)).unwrap();
        }

        let joined = env::join_paths([d1.path(), d2.path()]).unwrap();
        let path_str = joined.to_string_lossy();

        let first = resolve_in_path("mytool", &path_str, false);
        assert_eq!(first, vec![bin1.clone()]);

        let all = resolve_in_path("mytool", &path_str, true);
        assert_eq!(all, vec![bin1, bin2]);
    }
}
