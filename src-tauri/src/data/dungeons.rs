//! The dungeons: where each one's door is, its rooms, the keys it asks for and its bosses.
//!
//! The client's `DungeonData` (measured on 3.7.14.18 for format 7, `docs/data.md`; `main:docs/client.md`, "Dungeons",
//! D520): the only place the data says where a dungeon is. Which items are keys, and which the keyring holds (its
//! effects 814), are derived from the items by the groups' workstream.

use std::collections::HashSet;
use std::path::Path;

use serde::Deserialize;

use super::DataError;
use super::items::unique;
use super::manifest::Manifest;
use super::text::Text;

/// A dungeon.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Dungeon {
    pub id: i32,
    pub name: Text,
    /// The least level of a character to enter.
    pub min_level: i32,
    /// The level the client advises.
    pub optimal_player_level: i32,
    /// Its difficulty, 0 to 5; 0 on the expeditions.
    pub difficulty: i32,
    /// The map its door is on, outside.
    pub entrance_map_id: i32,
    /// The map one leaves it to.
    pub exit_map_id: i32,
    /// Its rooms' maps, in the client's order, which is not the order they are walked in. 7 of the dungeons' maps of
    /// 3.7.14.18 have no position: not checked.
    pub room_map_ids: Vec<i32>,
    /// Whether the keyring opens it (107 dungeons).
    pub on_keyring: bool,
    /// The items it asks for to enter, its keys.
    pub required_items: Vec<RequiredItem>,
    /// Its bosses, ids of the monsters.
    pub boss_ids: Vec<i32>,
}

/// An item a dungeon asks for, and how many: one of each on 3.7.14.18, 127 of the 133 a key of type 84.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RequiredItem {
    pub item_id: i32,
    pub quantity: i32,
}

/// Reads the dungeons that `manifest` lists in `folder`, refusing them when an id is held twice, or a dungeon asks for
/// an item of `items` lacks or names a boss `monsters` lacks.
pub fn load(
    folder: &Path,
    manifest: &Manifest,
    items: &HashSet<i32>,
    monsters: &HashSet<i32>,
) -> Result<Vec<Dungeon>, DataError> {
    checked(manifest.read(folder, "dungeons")?, items, monsters)
}

fn checked(dungeons: Vec<Dungeon>, items: &HashSet<i32>, monsters: &HashSet<i32>) -> Result<Vec<Dungeon>, DataError> {
    unique("dungeons", dungeons.iter().map(|dungeon| dungeon.id))?;
    for dungeon in &dungeons {
        let record = || format!("dungeon {}", dungeon.id);
        if let Some(item) = dungeon
            .required_items
            .iter()
            .find(|item| !items.contains(&item.item_id))
        {
            return Err(DataError::Reference {
                record: record(),
                field: "requiredItems",
                target: item.item_id,
            });
        }
        if let Some(&boss) = dungeon.boss_ids.iter().find(|boss| !monsters.contains(boss)) {
            return Err(DataError::Reference {
                record: record(),
                field: "bossIds",
                target: boss,
            });
        }
    }
    Ok(dungeons)
}

#[cfg(test)]
mod tests {
    use super::*;

    // The extractor's own tests write this file byte for byte (tools/extractor/tests/Dungeons/).
    const DUNGEONS: &str = include_str!("../../../tools/extractor/tests/fixtures/dungeons/dungeons.json");

    fn fixtures() -> Vec<Dungeon> {
        serde_json::from_str(DUNGEONS).unwrap_or_else(|error| panic!("{error}"))
    }

    #[test]
    fn reads_the_dungeons_the_extractor_writes() {
        let dungeons =
            checked(fixtures(), &HashSet::from([303]), &HashSet::from([47])).unwrap_or_else(|error| panic!("{error}"));
        let first = &dungeons[0];
        assert_eq!(
            (first.min_level, first.entrance_map_id, first.on_keyring),
            (20, 120_063_489, true)
        );
        assert_eq!(first.room_map_ids, [121_373_185, 121_374_209]);
        assert_eq!(
            first.required_items,
            [RequiredItem {
                item_id: 303,
                quantity: 1
            }]
        );
        assert_eq!(first.boss_ids, [47]);
        assert_eq!((dungeons[1].difficulty, dungeons[1].on_keyring), (0, false));
    }

    #[test]
    fn refuses_an_item_or_a_boss_the_folder_lacks_or_an_id_held_twice() {
        assert!(matches!(
            checked(fixtures(), &HashSet::new(), &HashSet::from([47])),
            Err(DataError::Reference {
                field: "requiredItems",
                target: 303,
                ..
            })
        ));
        assert!(matches!(
            checked(fixtures(), &HashSet::from([303]), &HashSet::new()),
            Err(DataError::Reference {
                field: "bossIds",
                target: 47,
                ..
            })
        ));
        let mut twice = fixtures();
        twice[1].id = 1;
        assert!(matches!(
            checked(twice, &HashSet::from([303]), &HashSet::from([47])),
            Err(DataError::Duplicate {
                table: "dungeons",
                id: 1
            })
        ));
    }
}
