//! Device renders and hotspots, from the local image cache. A model without
//! images shows none: Molette downloads nothing.

use std::fs;
use std::path::PathBuf;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use molette_assets::index::{
    BUTTONS_RENDER_FILES, DeviceEntry, FRONT_RENDER_FILES, INDEX_NAME, Index, METADATA_FILES,
};
use molette_assets::{DepotManifest, Metadata, safe_component_path};
use molette_core::device::DeviceModelInfo;
use molette_core::paths;
use serde::Deserialize;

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
}
