//! A map's cells, as the live view draws them (`docs/game.md`, "In the app"): read from the game data's maps on demand,
//! one file at a time, never at start (`docs/data.md`).

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::data::MapData;
use crate::ipc::shared::{LoadedData, Unfinished, blocking};

/// What the live view draws of a map: its 560 cells and its interactive elements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MapCells {
    /// Each cell's flags, as `docs/data.md` packs them: bit 0 walkable, bit 1 line of sight.
    pub flags: Vec<u16>,
    /// The cells that lead to another map.
    pub exits: Vec<u16>,
    /// The interactive elements, each with its cell, or −1 for one drawn without a cell.
    pub elements: Vec<ElementAt>,
}

/// An interactive element of the map and its cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ElementAt {
    pub id: i32,
    pub cell: i32,
}

impl MapCells {
    fn new(map: MapData) -> Self {
        Self {
            flags: map.flags,
            // `mapChange` is written only where a cell leads somewhere (`docs/data.md`).
            exits: map.map_change.into_keys().collect(),
            elements: map
                .elements
                .into_iter()
                .map(|element| ElementAt {
                    id: element.id,
                    cell: element.cell_id,
                })
                .collect(),
        }
    }
}

/// The cells of the map `map_id` from the packed game data, read off the main thread; why not, when there is no data
/// or no such map.
#[tauri::command]
#[specta::specta]
pub async fn map_cells(map_id: u32, data: tauri::State<'_, LoadedData>) -> Result<MapCells, MapError> {
    let (manifest, folder) = source(&data)?;
    blocking(move || match crate::data::read_map(&folder, &manifest, map_id) {
        Ok(Some(map)) => Ok(MapCells::new(map)),
        Ok(None) => Err(MapError::NoSuchMap),
        Err(error) => Err(MapError::NotRead {
            reason: error.to_string(),
        }),
    })
    .await
}

/// Why a map's cells were not read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MapError {
    /// The app has no game data, or does not know its folder: why, as it came.
    NoData { reason: String },
    /// The game data holds no map of this id.
    NoSuchMap,
    /// The map's file does not read, or the read stopped: why, in the system's words.
    NotRead { reason: String },
}

impl Unfinished for MapError {
    fn unfinished(reason: String) -> Self {
        Self::NotRead { reason }
    }
}

/// What the maps are read from: the data's manifest and folder, or why there is none.
fn source(data: &LoadedData) -> Result<(crate::data::Manifest, std::path::PathBuf), MapError> {
    match (&data.0, &data.1) {
        (Ok(game), Some(folder)) => Ok((game.manifest.clone(), folder.clone())),
        (Err(error), _) => Err(MapError::NoData {
            reason: error.to_string(),
        }),
        (Ok(_), None) => Err(MapError::NoData {
            reason: "the game data's folder is unknown".into(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipc::shared::Unloaded;

    #[test]
    fn reads_no_map_without_game_data() {
        assert_eq!(
            source(&LoadedData(Err(Unloaded::NoResources("no data".into())), None)).err(),
            Some(MapError::NoData {
                reason: "no data".into()
            })
        );
    }

    // The extractor's own tests write this file byte for byte (tools/extractor/tests/Maps/MapTablesTests.cs).
    const MAPS: &str = include_str!("../../../../tools/extractor/tests/fixtures/maps/7.json");

    #[test]
    fn draws_a_maps_cells_its_exits_and_its_elements() {
        let maps: Vec<MapData> = serde_json::from_str(MAPS).unwrap_or_else(|error| panic!("{error}"));
        let map = maps.into_iter().next().unwrap_or_else(|| panic!("no map"));

        let cells = MapCells::new(map);

        assert_eq!(cells.flags.len(), 560);
        assert!(cells.exits.contains(&0));
        assert_eq!(cells.elements[0], ElementAt { id: 465_453, cell: 300 });
    }
}
