//! What the commands of every workstream share: the packed data loaded at start, the player's files, and a name in
//! the app's two languages.

use std::path::Path;

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::Manager;

use crate::data::{Breed, World};
use crate::storage::Store;

/// The packed data, read once at start, or why it could not be, and its folder, whose maps are read on demand.
pub struct LoadedData(
    pub Result<crate::data::GameData, String>,
    pub Option<std::path::PathBuf>,
);

impl LoadedData {
    /// What the data names (the world, the breeds and their heads' folder), when there is data.
    pub(crate) fn named(&self) -> Option<Named<'_>> {
        let data = self.0.as_ref().ok()?;
        Some(Named {
            world: &data.world,
            breeds: &data.breeds,
            folder: self.1.as_deref(),
        })
    }

    /// Reads the data folder Tauri bundles as a resource.
    pub fn load(app: &tauri::AppHandle) -> Self {
        let folder = app.path().resource_dir().map(|resources| resources.join("data"));
        match folder {
            Ok(folder) => Self(
                crate::data::GameData::load(&folder).map_err(|error| error.to_string()),
                Some(folder),
            ),
            Err(error) => Self(Err(error.to_string()), None),
        }
    }
}

/// The player's folder: `Documents/D3B`, or the app's data folder on a system without a documents folder (ADR 0015).
pub fn open_store(app: &tauri::AppHandle) -> PlayersFiles {
    let paths = app.path();
    let root = paths
        .document_dir()
        .map(|documents| documents.join("D3B"))
        .or_else(|_| paths.app_data_dir());
    PlayersFiles(root.ok().map(Store::new))
}

/// The player's files, or none when the system names no folder for them.
pub struct PlayersFiles(pub(in crate::ipc) Option<Store>);

impl PlayersFiles {
    /// The player's files in `store`, for the tests.
    #[cfg(test)]
    pub(crate) fn new(store: Option<Store>) -> Self {
        Self(store)
    }

    /// The player's folder, when the system names one.
    pub(crate) fn store(&self) -> Option<&Store> {
        self.0.as_ref()
    }
}

/// A name in the app's two languages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Names {
    pub fr: String,
    pub en: String,
}

/// What the game data names a view with.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Named<'a> {
    pub world: &'a World,
    /// The breeds, in order of id.
    pub breeds: &'a [Breed],
    /// The data's folder, which holds the heads; `None` when unknown.
    pub folder: Option<&'a Path>,
}
