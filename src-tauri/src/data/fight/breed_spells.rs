//! The breeds' spells, in pairs of which a character uses one, the Roublard's bombs and walls, and the breeds' spells'
//! icons.
//!
//! The client's `SpellVariantData`, `SpellBombData` and `SpellBombWallData` (measured on 3.7.14.18 for format 7,
//! `docs/data.md`): which spells a fight's settings offer to use or to forbid for a breed, with their icons, and the
//! bombs' mechanism (D290). Breed 19, which `breeds.json` lacks, holds the 13 pairs every character has.

use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use super::super::DataError;
use super::super::manifest::Manifest;
use super::Spell;

/// The folder of the spells' icons, as the manifest's names and paths start.
const ICONS: &str = "icons/spells/";

/// A pair of a breed's spells, of which a character uses one at a time.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpellVariant {
    pub id: i32,
    /// Its breed: 1 to 18 and 20, or 19 for the pairs every character has, such as Maîtrise des Invocations.
    pub breed_id: i32,
    /// Its two spells: the first is the breed's own, the second its variant.
    pub spell_ids: [i32; 2],
}

/// A Roublard's bomb, keyed by the monster it is. Its spells and wall are not checked: on 3.7.14.18, bombs 3103, 6737
/// and 8337 name spells, and 3103 and 8337 walls, the client lacks, and wall 12 a spell it lacks.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpellBomb {
    /// The monster the bomb is.
    pub id: i32,
    /// The spell it casts when another bomb's explosion reaches it.
    pub chain_reaction_spell_id: i32,
    /// The spell it casts when it explodes.
    pub explod_spell_id: i32,
    /// The wall it draws with a bomb of its kind, an id of `spell-bomb-walls.json`.
    pub wall_id: i32,
    pub instant_spell_id: i32,
    /// The client's `comboCoeff`, 100 on one bomb.
    pub combo_coeff: i32,
}

/// A wall two bombs draw between them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpellBombWall {
    pub id: i32,
    /// The spell it casts on who crosses it.
    pub spell_id: i32,
    /// Its colour, the client's RGB number.
    pub color: i32,
    /// Whether it is drawn only in line.
    pub linear: bool,
    /// The least and the most cells between its two bombs.
    pub min_hop: i32,
    pub max_hop: i32,
}

/// The file of a spell's icon, relative to the data folder: a breed's spell's, the folder holding every one.
pub fn icon_file(spell: &Spell) -> String {
    format!("{ICONS}{}.png", spell.icon_id)
}

/// Refuses the variants when one names a spell the folder lacks, a spell is in two, or a spell's icon is missing from
/// `manifest`. That a breed's spell is named and described is the extractor's to check: it fails on one that is not.
pub fn check(variants: &[SpellVariant], spells: &[Spell], manifest: &Manifest) -> Result<(), DataError> {
    let icons: HashSet<&str> = manifest
        .tables
        .iter()
        .filter(|table| table.name.starts_with(ICONS) && table.path == format!("{}.png", table.name))
        .map(|table| table.path.as_str())
        .collect();
    let by_id: HashMap<i32, &Spell> = spells.iter().map(|spell| (spell.id, spell)).collect();
    let mut named = HashSet::new();
    for variant in variants {
        for &id in &variant.spell_ids {
            let Some(spell) = by_id.get(&id) else {
                return Err(DataError::Reference {
                    record: format!("spell variant {}", variant.id),
                    field: "spellIds",
                    target: id,
                });
            };
            if !named.insert(id) {
                return Err(DataError::Duplicate {
                    table: "spell variants' spells",
                    id,
                });
            }
            let file = icon_file(spell);
            if !icons.contains(file.as_str()) {
                return Err(DataError::MissingTable(file.trim_end_matches(".png").to_owned()));
            }
        }
    }
    Ok(())
}
