//! What the commands of every workstream share: the packed data loaded at start, the player's files, a name in the
//! app's two languages, and the one way a command runs its work away from the webview's thread.

use std::path::Path;

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::Manager;

use crate::data::{Breed, DataError, World};
use crate::storage::Store;

/// The packed data, read once at start, or why it could not be, and its folder, whose maps are read on demand.
pub struct LoadedData(
    pub Result<crate::data::GameData, Unloaded>,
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
                crate::data::GameData::load(&folder).map_err(Unloaded::from),
                Some(folder),
            ),
            Err(error) => Self(Err(Unloaded::NoResources(error.to_string())), None),
        }
    }
}

/// Why the packed data was not loaded at start.
#[derive(Debug, thiserror::Error)]
pub enum Unloaded {
    /// The system names no folder for the app's resources: its own words.
    #[error("{0}")]
    NoResources(String),
    #[error(transparent)]
    Data(#[from] DataError),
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

/// A name in the five languages of the client and the interface (ADR 0008, ADR 0031).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Names {
    pub fr: String,
    pub en: String,
    pub de: String,
    pub es: String,
    pub pt: String,
}

impl From<&crate::data::Text> for Names {
    fn from(text: &crate::data::Text) -> Self {
        Self {
            fr: text.fr.clone(),
            en: text.en.clone(),
            de: text.de.clone(),
            es: text.es.clone(),
            pt: text.pt.clone(),
        }
    }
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

/// A command's error for work run away from the webview's thread that stopped before it returned: a bug, which the
/// error carries in the system's words.
pub(in crate::ipc) trait Unfinished {
    fn unfinished(reason: String) -> Self;
}

/// Runs `work` on Tauri's blocking threads, away from the webview's: the player's files and the game data are read and
/// written there, where a sync client or the trash may hold them. Work that stops before it returns gives
/// [`Unfinished::unfinished`].
pub(in crate::ipc) async fn blocking<T, E>(work: impl FnOnce() -> Result<T, E> + Send + 'static) -> Result<T, E>
where
    T: Send + 'static,
    E: Unfinished + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(work)
        .await
        .unwrap_or_else(|error| Err(E::unfinished(error.to_string())))
}

#[cfg(test)]
mod tests {
    use super::Names;
    use crate::data::Text;

    #[test]
    fn a_name_keeps_the_five_languages_of_the_data() {
        let text = Text {
            fr: "Blé".into(),
            en: "Wheat".into(),
            de: "Weizen".into(),
            es: "Trigo".into(),
            pt: "Trigo comum".into(),
        };
        let names = Names::from(&text);
        assert_eq!(
            [names.fr, names.en, names.de, names.es, names.pt],
            ["Blé", "Wheat", "Weizen", "Trigo", "Trigo comum"]
        );
    }
}
