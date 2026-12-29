//! The image cache: which render, colour variant and control hotspots belong to
//! a device. Everything is read from local files.

mod error;
mod files;
pub mod index;
pub mod manifest;
pub mod metadata;

pub use error::AssetError;
pub use files::safe_component_path;
pub use index::{
    BUTTONS_RENDER_FILES, DeviceEntry, FRONT_RENDER_FILES, FileEntry, INDEX_NAME, Index,
    METADATA_FILES,
};
pub use manifest::{DepotManifest, ManifestDevice, ManifestResource, variant_model_id};
pub use metadata::{Assignment, Direction, ImageEntry, Metadata, Origin, Point};
