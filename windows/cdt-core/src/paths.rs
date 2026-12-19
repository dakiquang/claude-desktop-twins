use std::path::PathBuf;

use crate::error::CdtError;

/// Resolved CDT paths for a given root.
///
/// The root directory is determined by:
/// 1. The `CDT_HOME` environment variable, if set.
/// 2. Otherwise, `%USERPROFILE%\ClaudeDesktopTwins` on Windows.
///
/// > **Note:** The fallback path `%USERPROFILE%\ClaudeDesktopTwins` is provisional
/// > and will be refined after the Phase 1 spike (D1).
pub struct Paths {
    root: PathBuf,
}

impl Paths {
    /// Create a Paths instance rooted at `root`, without consulting env vars.
    ///
    /// Ensures the directory exists.
    #[cfg(test)]
    pub fn with_root(root: std::path::PathBuf) -> Result<Self, CdtError> {
        std::fs::create_dir_all(&root)?;
        Ok(Paths { root })
    }

    /// Resolve the CDT home directory.
    ///
    /// Checks `CDT_HOME` first; falls back to `%USERPROFILE%\ClaudeDesktopTwins`.
    pub fn resolve() -> Result<Self, CdtError> {
        let root = if let Ok(home) = std::env::var("CDT_HOME") {
            PathBuf::from(home)
        } else {
            // On non-Windows platforms (e.g. macOS for testing), simulate.
            #[cfg(windows)]
            {
                let profile = std::env::var("USERPROFILE")
                    .map_err(|_| CdtError::Logic("USERPROFILE not set".into()))?;
                PathBuf::from(profile).join("ClaudeDesktopTwins")
            }
            #[cfg(not(windows))]
            {
                // For testing on macOS/Linux: use a temp directory or HOME.
                let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
                PathBuf::from(home).join(".local/share/ClaudeDesktopTwins")
            }
        };

        let paths = Paths { root };
        // Ensure the directory exists so callers do not get I/O errors
        // on first use (read, create, or list).
        std::fs::create_dir_all(&paths.root)?;
        Ok(paths)
    }

    /// Returns the path to `accounts.json`.
    pub fn accounts_file(&self) -> PathBuf {
        self.root.join("accounts.json")
    }

    /// Returns the profile directory for the given account slug.
    pub fn profile_dir(&self, slug: &str) -> PathBuf {
        self.root.join("profiles").join(slug)
    }

    /// Returns the backups directory.
    pub fn backups_dir(&self) -> PathBuf {
        self.root.join("backups")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn resolve_uses_cdt_home() {
        let tmp = TempDir::with_prefix("cdt-test-").unwrap();
        std::env::set_var("CDT_HOME", tmp.path());
        let paths = Paths::resolve().unwrap();
        assert_eq!(paths.root, tmp.path());
        std::env::remove_var("CDT_HOME");
    }

    #[test]
    fn accounts_file_path() {
        let tmp = TempDir::with_prefix("cdt-test-").unwrap();
        let paths = Paths::with_root(tmp.path().to_path_buf()).unwrap();
        assert_eq!(paths.accounts_file(), tmp.path().join("accounts.json"));
    }

    #[test]
    fn profile_dir_path() {
        let tmp = TempDir::with_prefix("cdt-test-").unwrap();
        let paths = Paths::with_root(tmp.path().to_path_buf()).unwrap();
        assert_eq!(
            paths.profile_dir("work"),
            tmp.path().join("profiles").join("work")
        );
    }

    #[test]
    fn backups_dir_path() {
        let tmp = TempDir::with_prefix("cdt-test-").unwrap();
        let paths = Paths::with_root(tmp.path().to_path_buf()).unwrap();
        assert_eq!(paths.backups_dir(), tmp.path().join("backups"));
    }

    #[test]
    fn root_is_created() {
        let tmp = TempDir::with_prefix("cdt-test-").unwrap();
        let cdt_home = tmp.path().join("ClaudeDesktopTwins");
        std::env::set_var("CDT_HOME", &cdt_home);
        let paths = Paths::resolve().unwrap();
        assert!(paths.root.exists());
        std::env::remove_var("CDT_HOME");
    }
}
