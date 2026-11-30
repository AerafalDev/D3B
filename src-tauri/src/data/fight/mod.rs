//! What a fight reads from the game data: format 7's effects and characteristics, then the spells, the states, the
//! breeds' spells and the monsters' (the owner, 2026-11-30, `docs/data.md`). The fight workstream derives from them
//! what each spell does; this module only reads the tables and refuses a folder whose references break.

mod effects;

use std::path::Path;

pub use effects::{Characteristic, Effect};

use super::DataError;
use super::items::unique;
use super::manifest::Manifest;

/// The fight's tables of a data folder, each in order of id.
#[derive(Debug, Clone, PartialEq)]
pub struct FightTables {
    pub effects: Vec<Effect>,
    pub characteristics: Vec<Characteristic>,
}

impl FightTables {
    /// Reads the tables that `manifest` lists in `folder`, refusing them when an id is held twice or an effect's
    /// opposite is missing.
    pub fn load(folder: &Path, manifest: &Manifest) -> Result<Self, DataError> {
        Self {
            effects: manifest.read(folder, "effects")?,
            characteristics: manifest.read(folder, "characteristics")?,
        }
        .checked()
    }

    fn checked(self) -> Result<Self, DataError> {
        let effects = unique("effects", self.effects.iter().map(|effect| effect.id))?;
        unique(
            "characteristics",
            self.characteristics.iter().map(|characteristic| characteristic.id),
        )?;
        let orphan = self.effects.iter().find_map(|effect| {
            effect
                .opposite_id
                .filter(|opposite| !effects.contains(opposite))
                .map(|opposite| (effect.id, opposite))
        });
        if let Some((effect, opposite)) = orphan {
            return Err(DataError::Reference {
                record: format!("effect {effect}"),
                field: "oppositeId",
                target: opposite,
            });
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use effects::Operator;

    // The extractor's own tests write these files byte for byte (tools/extractor/tests/Effects/).
    const EFFECTS: &str = include_str!("../../../../tools/extractor/tests/fixtures/effects/effects.json");
    const CHARACTERISTICS: &str =
        include_str!("../../../../tools/extractor/tests/fixtures/effects/characteristics.json");

    fn read<T: serde::de::DeserializeOwned>(text: &str) -> Vec<T> {
        serde_json::from_str(text).unwrap_or_else(|error| panic!("{error}"))
    }

    fn fixtures() -> FightTables {
        FightTables {
            effects: read(EFFECTS),
            characteristics: read(CHARACTERISTICS),
        }
    }

    #[test]
    fn reads_the_effects_and_characteristics_the_extractor_writes() {
        let tables = fixtures().checked().unwrap_or_else(|error| panic!("{error}"));
        let water = &tables.effects[0];
        assert_eq!(water.action.as_deref(), Some("characterLifePointsLostFromWater"));
        assert_eq!((water.element_id, water.operator, water.opposite_id), (3, None, None));
        assert_eq!(
            water.description.as_ref().map(|text| text.fr.as_str()),
            Some("#1{~1~2 à }#2 (dommages Eau)")
        );
        let boost = &tables.effects[1];
        assert_eq!(
            (
                boost.characteristic_id,
                boost.operator,
                boost.bonus_type,
                boost.opposite_id
            ),
            (1, Some(Operator::Add), 1, Some(168))
        );
        assert_eq!((boost.priority, boost.power_rate), (12, 0.5));
        let loss = &tables.effects[2];
        assert_eq!(
            (loss.action.as_deref(), loss.operator, loss.in_percent),
            (None, Some(Operator::Remove), true)
        );
        assert_eq!(tables.characteristics[0].keyword, "actionPoints");
        assert_eq!(tables.characteristics[1].name, None);
    }

    #[test]
    fn refuses_an_operator_it_does_not_know() {
        let unknown = EFFECTS.replace(r#""operator":"+""#, r#""operator":"*""#);
        assert!(serde_json::from_str::<Vec<Effect>>(&unknown).is_err());
    }

    #[test]
    fn refuses_a_missing_opposite_or_an_id_held_twice() {
        let mut lacking = fixtures();
        lacking.effects.remove(2);
        assert!(matches!(
            lacking.checked(),
            Err(DataError::Reference { record, field: "oppositeId", target: 168 }) if record == "effect 111"
        ));
        let mut twice = fixtures();
        twice.effects[0].id = 111;
        assert!(matches!(
            twice.checked(),
            Err(DataError::Duplicate {
                table: "effects",
                id: 111
            })
        ));
        let mut twice = fixtures();
        twice.characteristics[1].id = 1;
        assert!(matches!(
            twice.checked(),
            Err(DataError::Duplicate {
                table: "characteristics",
                id: 1
            })
        ));
    }
}
