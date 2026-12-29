//! Takes over the settings of an OpenLogi installation, the project Molette
//! grew out of: once, by copy, and only when Molette has none of its own.

use std::fs;
use std::io;
use std::path::Path;

use molette_core::config::{ConfigError, ConfigFile};
use molette_core::paths;
use tracing::{info, warn};

const FORMER_DIR: &str = "openlogi";

pub fn run() {
    let (Ok(config), Ok(data)) = (paths::config_dir(), paths::data_dir()) else {
        return;
    };
    let config_file = config.join(paths::CONFIG_FILE);
    let former = config.with_file_name(FORMER_DIR).join(paths::CONFIG_FILE);
    if config_file.exists() || !former.is_file() {
        return;
    }
    // The configuration comes last: it is what marks the import as done.
    let copied = copy_missing(&data.with_file_name(FORMER_DIR), &data)
        .and_then(|()| fs::create_dir_all(&config))
        .and_then(|()| fs::copy(&former, &config_file).map(drop));
    match copied {
        Ok(()) => info!("imported the settings of OpenLogi"),
        Err(error) => {
            warn!(%error, "could not import the settings of OpenLogi");
            return;
        }
    }
    if let Err(error) = follow_molette_updates() {
        warn!(%error, "kept the update preference of OpenLogi");
    }
}

/// What the user chose for OpenLogi's updates says nothing about Molette's.
fn follow_molette_updates() -> Result<(), ConfigError> {
    let (mut config, mut file) = ConfigFile::load_or_default()?;
    config.app_settings.auto_install_updates = true;
    file.save(&config)
}

/// Copy a directory without replacing anything. A missing source is empty.
fn copy_missing(from: &Path, to: &Path) -> io::Result<()> {
    if !from.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_missing(&entry.path(), &target)?;
        } else if !target.exists() {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::copy_missing;
    use std::fs;

    #[test]
    fn copies_nested_files_and_keeps_existing_ones() {
        let root = std::env::temp_dir().join(format!("molette-import-{}", std::process::id()));
        let (from, to) = (root.join("from"), root.join("to"));
        fs::create_dir_all(from.join("assets")).unwrap();
        fs::create_dir_all(&to).unwrap();
        fs::write(from.join("assets/a.png"), "a").unwrap();
        fs::write(from.join("kept"), "old").unwrap();
        fs::write(to.join("kept"), "new").unwrap();

        copy_missing(&from, &to).unwrap();
        copy_missing(&root.join("absent"), &to).unwrap();

        assert_eq!(fs::read_to_string(to.join("assets/a.png")).unwrap(), "a");
        assert_eq!(fs::read_to_string(to.join("kept")).unwrap(), "new");
        fs::remove_dir_all(root).unwrap();
    }
}
