use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::CdtError;
use crate::paths::Paths;

/// Schema version for forward compatibility with the Mac version.
const CURRENT_SCHEMA: u32 = 1;

/// A single account in the CDT registry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Account {
    /// Unique short identifier: `^[a-z0-9][a-z0-9-]{0,31}$`.
    pub slug: String,
    /// Human-readable label.
    pub label: String,
    /// Optional contact email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Color for visual identification (hex or named).
    pub color: String,
    /// Path to the profile directory.
    pub profile_dir: PathBuf,
    /// Optional path to a Claude Code project directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claude_code_dir: Option<PathBuf>,
}

/// Top-level accounts registry file format.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct RegistryFile {
    schema: u32,
    accounts: Vec<Account>,
}

/// Manages the `accounts.json` registry with atomic writes and file locking.
///
/// All mutations (`add`, `update`, `remove`) acquire an exclusive lock via a
/// separate `.lock` file before reading, modifying, and writing `accounts.json`
/// atomically. This prevents lost updates from concurrent writers.
pub struct Registry {
    paths: Paths,
}

impl Registry {
    /// Create a new registry backed by the given paths.
    pub fn new(paths: Paths) -> Self {
        Registry { paths }
    }

    /// Read all accounts from disk.
    /// Returns an empty list if the file does not exist.
    /// Does _not_ lock; use only when stale reads are acceptable.
    pub fn list(&self) -> Result<Vec<Account>, CdtError> {
        let path = self.paths.accounts_file();
        if !path.exists() {
            return Ok(Vec::new());
        }
        Ok(read_registry(&path)?.accounts)
    }

    /// Add a new account. Fails if a slug already exists.
    pub fn add(&self, account: Account) -> Result<(), CdtError> {
        validate_slug(&account.slug)?;
        self.with_exclusive_lock(|accounts| {
            if accounts.iter().any(|a| a.slug == account.slug) {
                return Err(CdtError::AccountAlreadyExists(account.slug.clone()));
            }
            accounts.push(account);
            Ok(())
        })
    }

    /// Update an existing account by slug.
    pub fn update(&self, account: Account) -> Result<(), CdtError> {
        validate_slug(&account.slug)?;
        let slug = account.slug.clone();
        self.with_exclusive_lock(|accounts| {
            let pos = accounts
                .iter()
                .position(|a| a.slug == slug)
                .ok_or_else(|| CdtError::AccountNotFound(slug.clone()))?;
            accounts[pos] = account;
            Ok(())
        })
    }

    /// Remove an account by slug.
    pub fn remove(&self, slug: &str) -> Result<(), CdtError> {
        let s = slug.to_string();
        self.with_exclusive_lock(|accounts| {
            let len_before = accounts.len();
            accounts.retain(|a| a.slug != s);
            if accounts.len() == len_before {
                return Err(CdtError::AccountNotFound(s));
            }
            Ok(())
        })
    }

    /// Acquire an exclusive lock, read accounts, apply `f`, and write atomically.
    ///
    /// The lock file is `accounts.json.lock` in the same directory. The lock is
    /// held for the entire read-modify-write cycle so that concurrent writers
    /// are serialized.
    fn with_exclusive_lock<F>(&self, f: F) -> Result<(), CdtError>
    where
        F: FnOnce(&mut Vec<Account>) -> Result<(), CdtError>,
    {
        let path = self.paths.accounts_file();

        // Ensure parent directory exists.
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let lock_path = path.with_extension("json.lock");
        let lock_file = std::fs::File::create(&lock_path)?;
        fs4::fs_std::FileExt::lock_exclusive(&lock_file)
            .map_err(|e| CdtError::Lock(e.to_string()))?;

        // Read current accounts under the lock. A file written by a newer
        // version is refused before any change, so it is never downgraded.
        let mut accounts = if path.exists() {
            read_registry(&path)?.accounts
        } else {
            Vec::new()
        };

        // Apply mutation.
        f(&mut accounts)?;

        // Write atomically: temp file then rename.
        let registry = RegistryFile {
            schema: CURRENT_SCHEMA,
            accounts,
        };
        let tmp_path = path.with_extension("json.tmp");
        {
            let file = std::fs::File::create(&tmp_path)?;
            serde_json::to_writer_pretty(&file, &registry)?;
            file.sync_all()?;
        }
        std::fs::rename(&tmp_path, &path)?;

        // Lock is released when `lock_file` is dropped.
        Ok(())
    }
}

/// Read `accounts.json`, refusing a schema newer than [`CURRENT_SCHEMA`].
fn read_registry(path: &std::path::Path) -> Result<RegistryFile, CdtError> {
    let file = std::fs::File::open(path)?;
    let data: RegistryFile = serde_json::from_reader(file)?;
    if data.schema > CURRENT_SCHEMA {
        return Err(CdtError::UnsupportedSchema(data.schema));
    }
    Ok(data)
}

/// Validate a slug: 1–32 chars, `[a-z0-9][a-z0-9-]*`, no leading hyphen.
fn validate_slug(slug: &str) -> Result<(), CdtError> {
    if slug.is_empty() || slug.len() > 32 {
        return Err(CdtError::InvalidSlug(slug.to_string()));
    }
    let mut chars = slug.chars();
    // First char: lowercase or digit, not hyphen.
    let first = chars.next().unwrap();
    if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
        return Err(CdtError::InvalidSlug(slug.to_string()));
    }
    // Remaining chars: lowercase, digit, or hyphen.
    for c in chars {
        if !c.is_ascii_lowercase() && !c.is_ascii_digit() && c != '-' {
            return Err(CdtError::InvalidSlug(slug.to_string()));
        }
    }
    Ok(())
}

/// Convenience: read schema version from the file without loading accounts.
pub fn read_schema_version(path: &std::path::Path) -> Result<Option<u32>, CdtError> {
    if !path.exists() {
        return Ok(None);
    }
    #[derive(Deserialize)]
    struct SchemaOnly {
        schema: u32,
    }
    let file = std::fs::File::open(path)?;
    let schema: SchemaOnly = serde_json::from_reader(file)?;
    Ok(Some(schema.schema))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;
    use tempfile::TempDir;

    fn make_paths(tmp: &TempDir) -> Paths {
        Paths::with_root(tmp.path().to_path_buf()).unwrap()
    }

    fn make_account(slug: &str, label: &str) -> Account {
        Account {
            slug: slug.to_string(),
            label: label.to_string(),
            email: None,
            color: "#ff0000".to_string(),
            profile_dir: PathBuf::from(format!("C:\\Users\\test\\profiles\\{}", slug)),
            claude_code_dir: None,
        }
    }

    #[test]
    fn add_and_list() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths = make_paths(&tmp);
        let reg = Registry::new(paths);

        let account = make_account("work", "Work");
        reg.add(account.clone()).unwrap();

        let list = reg.list().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0], account);
    }

    #[test]
    fn add_duplicate_rejected() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths = make_paths(&tmp);
        let reg = Registry::new(paths);

        reg.add(make_account("work", "Work")).unwrap();
        let err = reg.add(make_account("work", "Work 2")).unwrap_err();
        assert!(matches!(err, CdtError::AccountAlreadyExists(_)));
    }

    #[test]
    fn update_existing() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths = make_paths(&tmp);
        let reg = Registry::new(paths);

        reg.add(make_account("work", "Work")).unwrap();

        let mut updated = make_account("work", "Office");
        updated.email = Some("work@example.com".to_string());
        reg.update(updated.clone()).unwrap();

        let list = reg.list().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].label, "Office");
        assert_eq!(list[0].email.as_deref(), Some("work@example.com"));
    }

    #[test]
    fn update_nonexistent() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths = make_paths(&tmp);
        let reg = Registry::new(paths);

        let err = reg.update(make_account("ghost", "Ghost")).unwrap_err();
        assert!(matches!(err, CdtError::AccountNotFound(_)));
    }

    #[test]
    fn remove_existing() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths = make_paths(&tmp);
        let reg = Registry::new(paths);

        reg.add(make_account("work", "Work")).unwrap();
        reg.add(make_account("home", "Home")).unwrap();
        reg.remove("work").unwrap();

        let list = reg.list().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].slug, "home");
    }

    #[test]
    fn remove_nonexistent() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths = make_paths(&tmp);
        let reg = Registry::new(paths);

        let err = reg.remove("ghost").unwrap_err();
        assert!(matches!(err, CdtError::AccountNotFound(_)));
    }

    #[test]
    fn invalid_slug_empty_rejected() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths = make_paths(&tmp);
        let reg = Registry::new(paths);
        let err = reg.add(make_account("", "Bad")).unwrap_err();
        assert!(matches!(err, CdtError::InvalidSlug(_)));
    }

    #[test]
    fn invalid_slug_uppercase_rejected() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths = make_paths(&tmp);
        let reg = Registry::new(paths);
        let err = reg.add(make_account("UPPER", "Bad")).unwrap_err();
        assert!(matches!(err, CdtError::InvalidSlug(_)));
    }

    #[test]
    fn invalid_slug_space_rejected() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths = make_paths(&tmp);
        let reg = Registry::new(paths);
        let err = reg.add(make_account("has space", "Bad")).unwrap_err();
        assert!(matches!(err, CdtError::InvalidSlug(_)));
    }

    #[test]
    fn invalid_slug_leading_hyphen_rejected() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths = make_paths(&tmp);
        let reg = Registry::new(paths);
        let err = reg.add(make_account("-start", "Bad")).unwrap_err();
        assert!(matches!(err, CdtError::InvalidSlug(_)));
    }

    #[test]
    fn slug_32_chars_accepted() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths = make_paths(&tmp);
        let reg = Registry::new(paths);
        let slug32 = "a".repeat(32);
        reg.add(make_account(&slug32, "OK")).unwrap();
        let list = reg.list().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].slug, slug32);
    }

    #[test]
    fn slug_33_chars_rejected() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths = make_paths(&tmp);
        let reg = Registry::new(paths);
        let slug33 = "a".repeat(33);
        let err = reg.add(make_account(&slug33, "Bad")).unwrap_err();
        assert!(matches!(err, CdtError::InvalidSlug(_)));
    }

    #[test]
    fn concurrent_writes_no_loss() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths_shared = Paths::with_root(tmp.path().to_path_buf()).unwrap();

        let reg = Arc::new(Registry::new(paths_shared));
        let threads: Vec<_> = (0..2)
            .map(|t| {
                let reg = Arc::clone(&reg);
                thread::spawn(move || {
                    for i in 0..50 {
                        let slug = format!("t{}-a{:03}", t, i);
                        let _ = reg.add(make_account(&slug, &format!("Thread {} Item {}", t, i)));
                    }
                })
            })
            .collect();

        for t in threads {
            t.join().unwrap();
        }

        let list = reg.list().unwrap();
        // 2 threads × 50 = 100 accounts, all unique slugs.
        assert_eq!(list.len(), 100, "all 100 accounts must be present");

        // Verify no duplicates by slug.
        let mut slugs: Vec<_> = list.iter().map(|a| a.slug.clone()).collect();
        slugs.sort();
        slugs.dedup();
        assert_eq!(slugs.len(), 100, "no duplicate slugs");
    }

    #[test]
    fn newer_schema_is_never_rewritten() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths = make_paths(&tmp);
        let file = paths.accounts_file();
        let original = r##"{
  "schema": 2,
  "accounts": [
    {
      "slug": "work",
      "label": "Work",
      "color": "#ff0000",
      "profile_dir": "C:\\Users\\test\\profiles\\work",
      "added_in_schema_2": true
    }
  ]
}"##;
        std::fs::write(&file, original).unwrap();
        let reg = Registry::new(paths);

        let errors = [
            reg.add(make_account("home", "Home")).unwrap_err(),
            reg.update(make_account("work", "Office")).unwrap_err(),
            reg.remove("work").unwrap_err(),
            reg.list().unwrap_err(),
        ];
        for err in errors {
            assert!(matches!(err, CdtError::UnsupportedSchema(2)), "{err}");
        }
        assert_eq!(std::fs::read_to_string(&file).unwrap(), original);
    }

    #[test]
    fn list_empty_when_no_file() {
        let tmp = TempDir::with_prefix("cdt-reg-").unwrap();
        let paths = make_paths(&tmp);
        let reg = Registry::new(paths);

        // Don't create any accounts — just list.
        let list = reg.list().unwrap();
        assert!(list.is_empty());
    }
}
