//! The game data packed in the app.
//!
//! The .NET extractor (`tools/extractor`) writes one folder per client build: a `manifest.json` that lists every file
//! with its SHA-256, the JSON tables (the large ones in shards), the world map's tiles, the breeds' heads, and the
//! items' and jobs' icons, the monsters, the NPCs. A `client-<build>` release asset carries that folder; the release workflow puts it in `data/`, which Tauri bundles as a resource. Nothing
//! extracted from the client is ever committed (`docs/data.md`).

mod breeds;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the groups' workstream finds a dungeon, its keeper and its keys"
    )
)]
mod dungeons;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the fight workstream's AI classes the spells by their effects")
)]
mod fight;
mod game_data;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "D3B's blueprints per harvesting profession read them")
)]
mod items;
mod manifest;
mod map_flag;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the live view reads a map whole; the cells' bits are read by the paths of step 4"
    )
)]
mod maps;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "D3B's default blueprints compute their ranges from them, and Chasseur its meats, from step (v2.10)'s PR 2"
    )
)]
mod monsters;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the bank's kind finds its banker and the reply that opens it from step 4's R9"
    )
)]
mod npcs;
mod text;
mod world;

pub use breeds::{Breed, head_file};
pub use game_data::GameData;
pub use items::{Item, ItemTables};
pub use manifest::{DataError, Manifest};
pub use map_flag::MapFlag;
pub use maps::{CELL_COUNT, MapData, cell, read_map};
pub use monsters::Monster;
pub use text::Text;
pub use world::atlas::{atlas, hint_picture, hints_on, in_folder, tile_files};
#[cfg(test)]
pub use world::graph::{Edge, TransitionType, Vertex};
pub use world::graph::{Transition, WorldGraph};
pub use world::world_maps::{Hint, HintKind, WorldMap};
pub use world::{MapPosition, SubArea, World};

/// The format of the folder this version of the code reads. The extractor writes the same number in the manifest
/// (`DataFolder.Format`); a different one is refused rather than half read. Format 2 adds the breeds and their heads,
/// format 3 the items, their types, the jobs and their skills, and the items' and jobs' icons, format 4 the world map's
/// hints, their categories and their pictures, format 5 the monsters, their grades' levels, their drops and their
/// flags, their races and super races, format 6 the NPCs, their actions and their dialogs' questions and replies, format 7
/// the fight's tables, its effects and characteristics first.
pub const FORMAT: u32 = 7;

#[cfg(test)]
mod tests {
    #[test]
    fn the_release_fetches_the_data_of_this_format() {
        // The release workflow and `data:fetch` download the asset of the format `.github/game-data.json` names.
        let text = include_str!("../../../.github/game-data.json");
        let config: serde_json::Value = serde_json::from_str(text).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(config["format"].as_u64(), Some(u64::from(super::FORMAT)));
    }
}
