//! Device renders and hotspots from OpenLogi's asset cache, shared with the
//! OpenLogi app. A model that is not cached yet is downloaded once, unless the
//! user turned asset downloads off.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use openlogi_assets::http::safe_component_path;
use openlogi_assets::index::{
    BUTTONS_RENDER_FILES, DeviceEntry, FRONT_RENDER_FILES, INDEX_NAME, Index, METADATA_FILES,
};
use openlogi_assets::{AssetRegistry, DepotManifest, Metadata};
use openlogi_core::device::DeviceModelInfo;
use openlogi_core::paths;
use serde::Deserialize;
use tracing::warn;

/// Model ids a download was already attempted for in this session.
#[derive(Default)]
pub struct Downloads(Mutex<HashSet<String>>);

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderSide {
    Front,
    Buttons,
}

/// One of Logitech's named control slots, in percent of the buttons render.
#[derive(Debug, Clone, PartialEq)]
pub struct Hotspot {
    pub slot: String,
    pub x: f32,
    pub y: f32,
}

pub struct Depot {
    dir: PathBuf,
    pub entry: DeviceEntry,
    variant: u8,
}

fn cache_root() -> Option<PathBuf> {
    Some(paths::data_dir().ok()?.join("assets"))
}

/// Model ids to look up: exact ones first, then the bare product ids.
pub fn model_candidates(model: &DeviceModelInfo) -> Vec<String> {
    let ids = || model.model_ids.iter().filter(|id| **id != 0);
    ids()
        .map(|id| format!("{:x}{id:04x}", model.extended_model_id))
        .chain(ids().map(|id| format!("{id:04x}")))
        .collect()
}

fn find<'a>(index: &'a Index, candidates: &[String]) -> Option<(&'a str, &'a DeviceEntry)> {
    candidates
        .iter()
        .find_map(|id| index.find_by_model_id(id))
        .or_else(|| {
            candidates
                .iter()
                .find_map(|id| index.find_by_model_id_suffix(id))
        })
}

impl Depot {
    pub fn cached(candidates: &[String], variant: u8) -> Option<Self> {
        let root = cache_root()?;
        let index = Index::load_from(&root.join(INDEX_NAME)).ok()?;
        let (id, entry) = find(&index, candidates)?;
        Some(Self {
            dir: safe_component_path(&root, id, "asset depot").ok()?,
            entry: entry.clone(),
            variant,
        })
    }

    /// The render to show, as a `data:` URL. The device's colour variant comes
    /// first, then the plain render, then whatever variant the depot ships.
    pub fn render(&self, side: RenderSide) -> Option<String> {
        let (keys, names): (&[&str], _) = match side {
            RenderSide::Front => (&["device_image", "device_camera_image"], FRONT_RENDER_FILES),
            RenderSide::Buttons => (&["device_buttons_image"], BUTTONS_RENDER_FILES),
        };
        let manifest = DepotManifest::load_from(&self.dir.join("manifest.json")).ok();
        let own = manifest.iter().flat_map(|manifest| {
            self.entry.model_id_candidates().flat_map(|model| {
                keys.iter()
                    .filter_map(|key| manifest.resource_for_variant(model, self.variant, key))
            })
        });
        let any = manifest.iter().flat_map(|manifest| {
            manifest
                .devices
                .iter()
                .flat_map(|device| &device.resources)
                .filter(|resource| keys.contains(&resource.key.as_str()))
                .map(|resource| resource.src.as_str())
        });
        let bytes = own
            .chain(names)
            .chain(any)
            .filter_map(|name| safe_component_path(&self.dir, name, "asset file name").ok())
            .find_map(|path| fs::read(path).ok())?;
        Some(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
    }

    /// The manifest's render files for this device's colour variant.
    fn variant_files(&self) -> Vec<String> {
        let Ok(manifest) = DepotManifest::load_from(&self.dir.join("manifest.json")) else {
            return Vec::new();
        };
        self.entry
            .model_id_candidates()
            .flat_map(|model| {
                [
                    "device_image",
                    "device_buttons_image",
                    "device_camera_image",
                ]
                .into_iter()
                .filter_map(|key| manifest.resource_for_variant(model, self.variant, key))
            })
            .map(ToOwned::to_owned)
            .collect()
    }

    pub fn hotspots(&self) -> Vec<Hotspot> {
        let Some(metadata) = METADATA_FILES
            .iter()
            .find_map(|name| Metadata::load_from(&self.dir.join(name)).ok())
        else {
            return Vec::new();
        };
        metadata
            .assignments()
            .filter(|assignment| !assignment.slot_name.is_empty())
            .map(|assignment| Hotspot {
                slot: assignment.slot_name.clone(),
                x: assignment.marker.x,
                y: assignment.marker.y,
            })
            .collect()
    }

    fn is_complete(&self) -> bool {
        self.entry
            .baseline_files()
            .iter()
            .all(|name| self.dir.join(name).is_file())
    }
}

impl Downloads {
    /// Download the renders of a model that is not cached. Blocking; returns
    /// whether new files landed.
    pub fn ensure(&self, candidates: &[String], variant: u8) -> bool {
        let Some(first) = candidates.first() else {
            return false;
        };
        if Depot::cached(candidates, variant).is_some_and(|depot| depot.is_complete()) {
            return false;
        }
        if !self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(first.clone())
        {
            return false;
        }
        let Some(root) = cache_root() else {
            return false;
        };
        match download(&root, candidates, variant) {
            Ok(landed) => landed,
            Err(error) => {
                warn!(%error, "could not download the device render");
                false
            }
        }
    }
}

fn download(
    root: &Path,
    candidates: &[String],
    variant: u8,
) -> Result<bool, Box<dyn std::error::Error>> {
    fs::create_dir_all(root)?;
    let registry = AssetRegistry::load(None, root)?;
    let Some((id, entry)) = find(registry.index(), candidates) else {
        return Ok(false);
    };
    let dir = safe_component_path(root, id, "asset depot")?;
    fs::create_dir_all(&dir)?;
    let fetch = |name: &str| -> Result<(), Box<dyn std::error::Error>> {
        if let Some(file) = entry.files.iter().find(|file| file.name == name) {
            registry
                .client()
                .fetch_entry_if_stale(&entry.asset_path, &dir, file)?;
        }
        Ok(())
    };
    for name in entry.baseline_files() {
        fetch(name)?;
    }
    if let Some(name) = entry.preferred_file(&BUTTONS_RENDER_FILES) {
        fetch(name)?;
    }
    if let Some(depot) = Depot::cached(candidates, variant) {
        for name in depot.variant_files() {
            fetch(&name)?;
        }
    }
    Ok(true)
}
