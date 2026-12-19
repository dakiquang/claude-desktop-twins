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

/// Information extracted from an AppxManifest.xml.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MsixInfo {
    pub family: String,
    pub aumid: String,
    pub version: String,
}

/// Parse an AppxManifest.xml string and extract package identity fields.
///
/// This parses the XML without a full XML parser, using simple string matching.
/// In production, this would use the `quick-xml` crate or similar, but to keep
/// dependencies minimal for W0, we extract key elements from the XML text.
pub fn parse_appx_manifest(xml: &str) -> Result<MsixInfo, CdtError> {
    let family = extract_xml_content(xml, "PackageFamilyName")
        .ok_or_else(|| CdtError::Xml("missing PackageFamilyName".into()))?;
    let aumid = extract_xml_content(xml, "Application Id")
        .or_else(|| extract_xml_attr(xml, "Application", "Id"))
        .unwrap_or_else(|| "App".to_string());
    // Build AUMID: PackageFamilyName!ApplicationId
    let aumid_full = format!("{}!{}", family, aumid);
    let version = extract_xml_attr(xml, "Identity", "Version")
        .ok_or_else(|| CdtError::Xml("missing Identity Version".into()))?;

    Ok(MsixInfo {
        family,
        aumid: aumid_full,
        version,
    })
}

/// Extract the text content of an XML element by name.
/// Simple substring-based extraction; sufficient for well-known manifest schemas.
fn extract_xml_content(xml: &str, element: &str) -> Option<String> {
    let open = format!("<{}>", element);
    let close = format!("</{}>", element);

    let start = xml.find(&open)?;
    let content_start = start + open.len();
    let end = xml[content_start..].find(&close)?;
    Some(xml[content_start..content_start + end].trim().to_string())
}

/// Extract an attribute value from an XML element.
fn extract_xml_attr(xml: &str, element: &str, attr: &str) -> Option<String> {
    // Search for all occurrences of `<element`; ensure it is followed by a
    // space, `>`, or `/` to distinguish e.g. `<Application` from `<Applications`.
    let open = format!("<{}", element);
    let mut search_from = 0;
    while let Some(start) = xml[search_from..].find(&open) {
        let abs_start = search_from + start;
        let after_open = abs_start + open.len();
        let rest = &xml[after_open..];
        let next = rest.chars().next()?;
        if matches!(next, ' ' | '>' | '/' | '\t' | '\n' | '\r') {
            // Found the real element tag.
            let tag_end = rest.find('>')?;
            let tag_content = &rest[..tag_end];

            let patterns = [format!("{}=\"", attr), format!("{}='", attr)];
            for pat in &patterns {
                if let Some(pos) = tag_content.find(pat.as_str()) {
                    let val_start = pos + pat.len();
                    let quote_char = &pat[pat.len() - 1..];
                    let val_rest = &tag_content[val_start..];
                    if let Some(val_end) = val_rest.find(quote_char) {
                        return Some(val_rest[..val_end].to_string());
                    }
                }
            }
            return None; // element found but attr not present
        }
        // Skip this false match and continue.
        search_from = abs_start + open.len();
    }
    None
}

/// Stub: parse a Squirrel installation directory to extract version.
///
/// On a real Windows machine, this reads the `packages/RELEASES` file.
/// The full implementation requires running on Windows.
pub fn parse_squirrel_dir(_path: &Path) -> Result<String, CdtError> {
    Err(CdtError::NotImplemented(
        "parse_squirrel_dir requires Windows API access".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST_CLAUDE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10">
  <Identity Name="Claude" Publisher="CN=Anthropic" Version="2024.12.1.0" />
  <Properties>
    <DisplayName>Claude</DisplayName>
    <PublisherDisplayName>Anthropic PBC</PublisherDisplayName>
  </Properties>
  <Applications>
    <Application Id="App" Executable="Claude.exe" EntryPoint="Claude.App">
    </Application>
  </Applications>
  <PackageFamilyName>Claude_pzs8sxrjxfjjc</PackageFamilyName>
</Package>"#;

    const MANIFEST_ANTHROPIC: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10">
  <Identity Name="AnthropicPBC.Claude" Publisher="CN=Anthropic" Version="1.2.3.0" />
  <Properties>
    <DisplayName>Claude</DisplayName>
    <PublisherDisplayName>Anthropic PBC</PublisherDisplayName>
  </Properties>
  <Applications>
    <Application Id="ClaudeDesktop" Executable="Claude.exe" EntryPoint="Claude.App">
    </Application>
  </Applications>
  <PackageFamilyName>AnthropicPBC.Claude_fnn82j28hfe8t</PackageFamilyName>
</Package>"#;

    #[test]
    fn parse_claude_manifest() {
        let info = parse_appx_manifest(MANIFEST_CLAUDE).unwrap();
        assert_eq!(info.family, "Claude_pzs8sxrjxfjjc");
        assert_eq!(info.aumid, "Claude_pzs8sxrjxfjjc!App");
        assert_eq!(info.version, "2024.12.1.0");
    }

    #[test]
    fn parse_anthropic_manifest() {
        let info = parse_appx_manifest(MANIFEST_ANTHROPIC).unwrap();
        assert_eq!(info.family, "AnthropicPBC.Claude_fnn82j28hfe8t");
        assert_eq!(
            info.aumid,
            "AnthropicPBC.Claude_fnn82j28hfe8t!ClaudeDesktop"
        );
        assert_eq!(info.version, "1.2.3.0");
    }

    #[test]
    fn parse_missing_family() {
        let xml = "<Package></Package>";
        let err = parse_appx_manifest(xml).unwrap_err();
        assert!(matches!(err, CdtError::Xml(_)));
    }

    #[test]
    fn squirrel_stub_returns_not_implemented() {
        let result = parse_squirrel_dir(Path::new("C:\\Users\\test\\AppData\\Local\\Claude"));
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), CdtError::NotImplemented(_)));
    }
}
