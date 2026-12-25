use std::path::{Path, PathBuf};

use crate::error::CdtError;

/// Represents the two known Claude installation variants on Windows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaudeInstall {
    /// MSIX-packaged Claude (Windows Store delivery).
    Msix {
        /// Package family name, e.g. `Claude_pzs8sxrjxfjjc`.
        family: String,
        /// Application User Model ID.
        aumid: String,
        /// Path to the main executable.
        exe: PathBuf,
        /// Installed version string.
        version: String,
    },
    /// Squirrel-installed Claude (classic installer).
    Squirrel {
        /// Path to the main executable.
        exe: PathBuf,
        /// Installed version string.
        version: String,
    },
}

/// Fields extracted from a real AppxManifest.xml.
///
/// The real manifest does **not** have a `<PackageFamilyName>` element.
/// Family name is constructed from the install directory name (see
/// [`msix_from_install_dir`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppxIdentity {
    /// `Identity` Name attribute, e.g. `"Claude"` or `"AnthropicPBC.Claude"`.
    pub name: String,
    /// `Identity` Version attribute, e.g. `"2024.12.1.0"`.
    pub version: String,
    /// `Application` Id attribute, e.g. `"App"` or `"ClaudeDesktop"`.
    pub app_id: String,
    /// `Application` Executable attribute, e.g. `"Claude.exe"`.
    pub executable: String,
}

/// Parse an AppxManifest.xml and extract identity fields.
///
/// Reads the Name and Version attributes of the `Identity` element, and
/// the Id and Executable attributes of the `Application` element.
/// Returns an error if any field is missing.
pub fn parse_appx_manifest(xml: &str) -> Result<AppxIdentity, CdtError> {
    let name = extract_xml_attr(xml, "Identity", "Name")
        .ok_or_else(|| CdtError::Xml("missing Identity Name attribute".into()))?;
    let version = extract_xml_attr(xml, "Identity", "Version")
        .ok_or_else(|| CdtError::Xml("missing Identity Version attribute".into()))?;
    let app_id = extract_xml_attr(xml, "Application", "Id")
        .ok_or_else(|| CdtError::Xml("missing Application Id attribute".into()))?;
    let executable = extract_xml_attr(xml, "Application", "Executable")
        .ok_or_else(|| CdtError::Xml("missing Application Executable attribute".into()))?;

    Ok(AppxIdentity {
        name,
        version,
        app_id,
        executable,
    })
}

/// Build a `ClaudeInstall::Msix` from an install directory and its manifest.
///
/// The family name is derived from the directory name, which follows the
/// pattern `<Name>_<Version>_<Arch>__<PublisherId>`.
/// Family = `{Identity Name}_{PublisherId}`. The directory's Name and Version
/// must match the manifest, otherwise the directory belongs to another package.
pub fn msix_from_install_dir(dir: &Path, manifest_xml: &str) -> Result<ClaudeInstall, CdtError> {
    let id = parse_appx_manifest(manifest_xml)?;

    let dir_name = dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| CdtError::Xml("invalid install directory name".into()))?;

    let bad_dir = || {
        CdtError::Xml(format!(
            "directory name '{}' is not <Name>_<Version>_<Arch>__<PublisherId>",
            dir_name
        ))
    };
    let (package, publisher_id) = dir_name.split_once("__").ok_or_else(bad_dir)?;
    let parts: Vec<&str> = package.split('_').collect();
    let [dir_package_name, dir_version, arch] = parts[..] else {
        return Err(bad_dir());
    };
    if arch.is_empty() || publisher_id.is_empty() || publisher_id.contains('_') {
        return Err(bad_dir());
    }
    if dir_package_name != id.name || dir_version != id.version {
        return Err(CdtError::Xml(format!(
            "directory '{}' does not match manifest identity {} {}",
            dir_name, id.name, id.version
        )));
    }

    let family = format!("{}_{}", id.name, publisher_id);
    let aumid = format!("{}!{}", family, id.app_id);
    let exe = dir.join(&id.executable);

    Ok(ClaudeInstall::Msix {
        family,
        aumid,
        exe,
        version: id.version,
    })
}

/// Discover the highest-version Squirrel installation under `root`.
///
/// Squirrel installs each version in a directory named `app-<semver>`
/// (e.g. `app-1.10.0`). This function picks the directory with the
/// highest version number and returns a `ClaudeInstall::Squirrel`.
pub fn squirrel_from_root(root: &Path) -> Result<ClaudeInstall, CdtError> {
    let mut best_version: Option<(PathBuf, Vec<u32>)> = None;

    let entries = std::fs::read_dir(root).map_err(|e| {
        CdtError::Logic(format!(
            "cannot read squirrel dir {}: {}",
            root.display(),
            e
        ))
    })?;

    for entry in entries {
        let entry = entry.map_err(|e| {
            CdtError::Logic(format!("cannot read entry in {}: {}", root.display(), e))
        })?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if let Some(ver_str) = name_str.strip_prefix("app-") {
            let Some(parts) = parse_semver(ver_str) else {
                continue; // not a plain numeric version
            };
            let path = entry.path();
            match &best_version {
                None => best_version = Some((path, parts)),
                Some((_, best_parts)) => {
                    if compare_parts(&parts, best_parts) == std::cmp::Ordering::Greater {
                        best_version = Some((path, parts));
                    }
                }
            }
        }
    }

    let (dir, _parts) =
        best_version.ok_or_else(|| CdtError::Logic("no app-<version> directory found".into()))?;

    let exe = dir.join("claude.exe");
    if !exe.exists() {
        return Err(CdtError::Logic(format!(
            "claude.exe not found at {}",
            exe.display()
        )));
    }

    // Version is the directory name stripped of "app-" prefix.
    let ver_str = dir
        .file_name()
        .unwrap()
        .to_string_lossy()
        .strip_prefix("app-")
        .unwrap()
        .to_string();

    Ok(ClaudeInstall::Squirrel {
        exe,
        version: ver_str,
    })
}

// ── helpers ────────────────────────────────────────────────────────────

/// Extract an attribute value from an XML element.
///
/// The attribute name must follow whitespace, so `Id` does not match
/// `ParentId`. Spaces around `=` and XML entities are not handled; the real
/// manifest from the Windows spike decides whether a full parser is needed.
fn extract_xml_attr(xml: &str, element: &str, attr: &str) -> Option<String> {
    let open = format!("<{}", element);
    let mut search_from = 0;
    while let Some(start) = xml[search_from..].find(&open) {
        let abs_start = search_from + start;
        let after_open = abs_start + open.len();
        let rest = &xml[after_open..];
        let next = rest.chars().next()?;
        if !matches!(next, ' ' | '>' | '/' | '\t' | '\n' | '\r') {
            search_from = abs_start + open.len();
            continue;
        }
        let tag_end = rest.find('>')?;
        let tag_content = &rest[..tag_end];

        let patterns = [format!("{}=\"", attr), format!("{}='", attr)];
        for pat in &patterns {
            for (pos, _) in tag_content.match_indices(pat.as_str()) {
                let after_space = tag_content[..pos]
                    .chars()
                    .next_back()
                    .is_some_and(char::is_whitespace);
                if !after_space {
                    continue;
                }
                let val_start = pos + pat.len();
                let quote_char = &pat[pat.len() - 1..];
                let val_rest = &tag_content[val_start..];
                if let Some(val_end) = val_rest.find(quote_char) {
                    return Some(val_rest[..val_end].to_string());
                }
            }
        }
        return None;
    }
    None
}

/// Split a version such as `1.10.0` into numeric parts for comparison.
///
/// Returns `None` when any part is not a plain number (`9.bad.0`,
/// `1.3.0-beta.1`), so such folders are never picked as the newest install.
fn parse_semver(s: &str) -> Option<Vec<u32>> {
    s.split('.')
        .map(|p| {
            if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) {
                p.parse::<u32>().ok()
            } else {
                None
            }
        })
        .collect()
}

/// Compare two semver part slices numerically.
fn compare_parts(a: &[u32], b: &[u32]) -> std::cmp::Ordering {
    for (x, y) in a.iter().zip(b.iter()) {
        match x.cmp(y) {
            std::cmp::Ordering::Equal => continue,
            other => return other,
        }
    }
    a.len().cmp(&b.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    // ── real AppxManifest fixtures (no <PackageFamilyName> element) ──

    const MANIFEST_CLAUDE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
         xmlns:mp="http://schemas.microsoft.com/appx/2014/phone/manifest"
         xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
         IgnorableNamespaces="uap mp">
  <Identity Name="Claude" Publisher="CN=Anthropic" Version="2024.12.1.0"
            ProcessorArchitecture="x64" />
  <Properties>
    <DisplayName>Claude</DisplayName>
    <PublisherDisplayName>Anthropic PBC</PublisherDisplayName>
    <Logo>Assets\StoreLogo.png</Logo>
  </Properties>
  <Dependencies>
    <TargetDeviceFamily Name="Windows.Universal" MinVersion="10.0.0.0"
                        MaxVersionTested="10.0.0.0" />
  </Dependencies>
  <Resources>
    <Resource Language="x-generate" />
  </Resources>
  <Applications>
    <Application Id="App" Executable="Claude.exe"
                 EntryPoint="Claude.App">
      <uap:VisualElements DisplayName="Claude"
                          Square150x150Logo="Assets\Square150x150Logo.png"
                          Square44x44Logo="Assets\Square44x44Logo.png"
                          Description="Claude by Anthropic"
                          BackgroundColor="transparent">
        <uap:DefaultTile Wide310x150Logo="Assets\Wide310x150Logo.png" />
        <uap:SplashScreen Image="Assets\SplashScreen.png" />
      </uap:VisualElements>
    </Application>
  </Applications>
</Package>"#;

    const MANIFEST_ANTHROPIC: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
         IgnorableNamespaces="uap mp">
  <Identity Name="AnthropicPBC.Claude" Publisher="CN=Anthropic"
            Version="1.2.3.0" ProcessorArchitecture="x64" />
  <Properties>
    <DisplayName>Claude</DisplayName>
    <PublisherDisplayName>Anthropic PBC</PublisherDisplayName>
  </Properties>
  <Applications>
    <Application Id="ClaudeDesktop" Executable="Claude.exe"
                 EntryPoint="Claude.App">
      <uap:VisualElements DisplayName="Claude"
                          Description="Claude desktop app"
                          BackgroundColor="transparent" />
    </Application>
  </Applications>
</Package>"#;

    // ── parse_appx_manifest tests ──

    #[test]
    fn parse_claude_manifest() {
        let id = parse_appx_manifest(MANIFEST_CLAUDE).unwrap();
        assert_eq!(id.name, "Claude");
        assert_eq!(id.version, "2024.12.1.0");
        assert_eq!(id.app_id, "App");
        assert_eq!(id.executable, "Claude.exe");
    }

    #[test]
    fn parse_anthropic_manifest() {
        let id = parse_appx_manifest(MANIFEST_ANTHROPIC).unwrap();
        assert_eq!(id.name, "AnthropicPBC.Claude");
        assert_eq!(id.version, "1.2.3.0");
        assert_eq!(id.app_id, "ClaudeDesktop");
        assert_eq!(id.executable, "Claude.exe");
    }

    #[test]
    fn parse_manifest_missing_identity_name() {
        let xml = r#"<Package><Identity Version="1.0.0.0" />
        <Applications><Application Id="App" Executable="C.exe" /></Applications></Package>"#;
        let err = parse_appx_manifest(xml).unwrap_err();
        assert!(matches!(err, CdtError::Xml(_)));
    }

    #[test]
    fn parse_manifest_missing_version() {
        let xml = r#"<Package><Identity Name="Foo" />
        <Applications><Application Id="App" Executable="C.exe" /></Applications></Package>"#;
        let err = parse_appx_manifest(xml).unwrap_err();
        assert!(matches!(err, CdtError::Xml(_)));
    }

    #[test]
    fn parse_manifest_missing_app_id() {
        let xml = r#"<Package><Identity Name="Foo" Version="1.0" />
        <Applications><Application Executable="C.exe" /></Applications></Package>"#;
        let err = parse_appx_manifest(xml).unwrap_err();
        assert!(matches!(err, CdtError::Xml(_)));
    }

    #[test]
    fn parse_manifest_missing_executable() {
        let xml = r#"<Package><Identity Name="Foo" Version="1.0" />
        <Applications><Application Id="App" /></Applications></Package>"#;
        let err = parse_appx_manifest(xml).unwrap_err();
        assert!(matches!(err, CdtError::Xml(_)));
    }

    // ── msix_from_install_dir tests ──

    /// Joined rather than written as one string, so the folder name is the
    /// last path component on macOS too, where `\` is not a separator.
    fn apps_dir(name: &str) -> PathBuf {
        Path::new("C:\\Program Files\\WindowsApps").join(name)
    }

    #[test]
    fn msix_from_dir_claude() {
        let dir = apps_dir("Claude_2024.12.1.0_x64__pzs8sxrjxfjjc");
        let install = msix_from_install_dir(&dir, MANIFEST_CLAUDE).unwrap();
        let expected_exe = dir.join("Claude.exe");
        match install {
            ClaudeInstall::Msix {
                family,
                aumid,
                exe,
                version,
            } => {
                assert_eq!(family, "Claude_pzs8sxrjxfjjc");
                assert_eq!(aumid, "Claude_pzs8sxrjxfjjc!App");
                assert_eq!(exe, expected_exe);
                assert_eq!(version, "2024.12.1.0");
            }
            _ => panic!("expected Msix variant"),
        }
    }

    #[test]
    fn msix_from_dir_anthropic() {
        let dir = apps_dir("AnthropicPBC.Claude_1.2.3.0_x64__fnn82j28hfe8t");
        let install = msix_from_install_dir(&dir, MANIFEST_ANTHROPIC).unwrap();
        match install {
            ClaudeInstall::Msix {
                family,
                aumid,
                exe,
                version,
            } => {
                assert_eq!(family, "AnthropicPBC.Claude_fnn82j28hfe8t");
                assert_eq!(aumid, "AnthropicPBC.Claude_fnn82j28hfe8t!ClaudeDesktop");
                assert_eq!(exe, dir.join("Claude.exe"));
                assert_eq!(version, "1.2.3.0");
            }
            _ => panic!("expected Msix variant"),
        }
    }

    #[test]
    fn msix_bad_dir_name_no_double_underscore() {
        let dir = apps_dir("Claude_1.0_x64");
        let err = msix_from_install_dir(&dir, MANIFEST_CLAUDE).unwrap_err();
        assert!(matches!(err, CdtError::Xml(_)));
    }

    #[test]
    fn msix_dir_without_version_and_arch_is_error() {
        let dir = apps_dir("Claude__wrong");
        let err = msix_from_install_dir(&dir, MANIFEST_CLAUDE).unwrap_err();
        assert!(matches!(err, CdtError::Xml(_)));
    }

    #[test]
    fn msix_dir_of_another_package_is_error() {
        let dir = apps_dir("Other_2024.12.1.0_x64__abc");
        let err = msix_from_install_dir(&dir, MANIFEST_CLAUDE).unwrap_err();
        assert!(matches!(err, CdtError::Xml(_)));
    }

    #[test]
    fn msix_dir_with_other_version_is_error() {
        let dir = apps_dir("Claude_1.0.0.0_x64__pzs8sxrjxfjjc");
        let err = msix_from_install_dir(&dir, MANIFEST_CLAUDE).unwrap_err();
        assert!(matches!(err, CdtError::Xml(_)));
    }

    #[test]
    fn attr_name_must_not_be_a_suffix_of_another_attr() {
        let xml = r#"<Package><Identity Name="Foo" Version="1.0" />
        <Applications><Application ParentId="Wrong" Id="Right" Executable="C.exe" /></Applications></Package>"#;
        let id = parse_appx_manifest(xml).unwrap();
        assert_eq!(id.app_id, "Right");
    }

    // ── squirrel_from_root tests ──

    #[test]
    fn squirrel_picks_highest_version() {
        let tmp = TempDir::with_prefix("squirrel-").unwrap();
        let root = tmp.path();

        // Create several app-<version> directories + one junk dir.
        fs::create_dir(root.join("app-1.2.3")).unwrap();
        fs::create_dir(root.join("app-1.10.0")).unwrap();
        fs::create_dir(root.join("app-2.0.0")).unwrap();
        fs::create_dir(root.join("not-an-app")).unwrap();
        fs::create_dir(root.join("app-nope")).unwrap(); // not semver

        // Only the highest dir gets claude.exe.
        fs::write(root.join("app-2.0.0").join("claude.exe"), b"fake").unwrap();

        let install = squirrel_from_root(root).unwrap();
        match install {
            ClaudeInstall::Squirrel { exe, version } => {
                assert_eq!(exe, root.join("app-2.0.0").join("claude.exe"));
                assert_eq!(version, "2.0.0");
            }
            _ => panic!("expected Squirrel variant"),
        }
    }

    #[test]
    fn squirrel_compares_versions_as_numbers() {
        let tmp = TempDir::with_prefix("squirrel-").unwrap();
        let root = tmp.path();
        // As strings "app-1.9.0" sorts after "app-1.10.0"; as numbers it is older.
        fs::create_dir(root.join("app-1.9.0")).unwrap();
        fs::create_dir(root.join("app-1.10.0")).unwrap();
        fs::write(root.join("app-1.10.0").join("claude.exe"), b"fake").unwrap();

        let install = squirrel_from_root(root).unwrap();
        assert_eq!(
            install,
            ClaudeInstall::Squirrel {
                exe: root.join("app-1.10.0").join("claude.exe"),
                version: "1.10.0".into(),
            }
        );
    }

    #[test]
    fn squirrel_skips_partly_numeric_folders() {
        let tmp = TempDir::with_prefix("squirrel-").unwrap();
        let root = tmp.path();
        fs::create_dir(root.join("app-2.0.0")).unwrap();
        fs::create_dir(root.join("app-9.bad.0")).unwrap();
        fs::create_dir(root.join("app-3.0.0-beta.1")).unwrap();
        fs::write(root.join("app-2.0.0").join("claude.exe"), b"fake").unwrap();

        let install = squirrel_from_root(root).unwrap();
        assert_eq!(
            install,
            ClaudeInstall::Squirrel {
                exe: root.join("app-2.0.0").join("claude.exe"),
                version: "2.0.0".into(),
            }
        );
    }

    #[test]
    fn squirrel_no_exe_is_error() {
        let tmp = TempDir::with_prefix("squirrel-").unwrap();
        let root = tmp.path();
        fs::create_dir(root.join("app-1.0.0")).unwrap();
        // No claude.exe inside.
        let err = squirrel_from_root(root).unwrap_err();
        assert!(matches!(err, CdtError::Logic(_)));
    }

    #[test]
    fn squirrel_no_version_dirs_is_error() {
        let tmp = TempDir::with_prefix("squirrel-").unwrap();
        let root = tmp.path();
        // No app-* directories at all.
        let err = squirrel_from_root(root).unwrap_err();
        assert!(matches!(err, CdtError::Logic(_)));
    }
}
