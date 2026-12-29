//! Reading the image cache, without ever leaving it.

use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::de::DeserializeOwned;

use crate::error::AssetError;

/// Load and parse a JSON document from disk.
pub(crate) fn load_json<T: DeserializeOwned>(path: &Path) -> Result<T, AssetError> {
    let bytes = read_bytes(path)?;
    serde_json::from_slice(&bytes).map_err(|source| AssetError::ParseJson {
        what: path.display().to_string(),
        source,
    })
}

/// The content of a cached file.
fn read_bytes(path: &Path) -> Result<Vec<u8>, AssetError> {
    fs::read(path).map_err(|source| AssetError::ReadFile {
        path: path.to_owned(),
        source,
    })
}

/// Join one untrusted registry component onto a trusted directory.
///
/// Metadata is expected to carry depot and file *names*, not paths. Rejecting
/// separators, absolute prefixes, and `.`/`..` keeps every read in the cache.
pub fn safe_component_path(
    base: &Path,
    component: &str,
    label: &str,
) -> Result<PathBuf, AssetError> {
    let reject = || AssetError::UnsafeComponent {
        label: label.to_owned(),
        component: component.to_owned(),
    };
    // `Path::components` never yields separators on the platform that didn't
    // produce them, so reject both kinds explicitly before consulting it.
    if component.is_empty() || component.contains('/') || component.contains('\\') {
        return Err(reject());
    }
    let mut parts = Path::new(component).components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(_)), None) => Ok(base.join(component)),
        _ => Err(reject()),
    }
}

#[cfg(test)]
mod tests {
    use super::safe_component_path;
    use std::path::Path;

    #[test]
    fn safe_component_path_accepts_plain_names() {
        assert_eq!(
            safe_component_path(Path::new("/cache"), "front_core.png", "asset").ok(),
            Some(Path::new("/cache").join("front_core.png"))
        );
        assert_eq!(
            safe_component_path(Path::new("/cache"), "mx_master_4", "depot").ok(),
            Some(Path::new("/cache").join("mx_master_4"))
        );
    }

    #[test]
    fn safe_component_path_rejects_traversal_and_separators() {
        for name in [
            "",
            ".",
            "..",
            "../LaunchAgents/x",
            "nested/file.png",
            "nested\\file.png",
            "/etc/passwd",
        ] {
            assert!(
                safe_component_path(Path::new("/cache"), name, "asset").is_err(),
                "{name:?} should be rejected"
            );
        }
    }
}
