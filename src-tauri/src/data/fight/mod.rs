//! What a fight reads from the game data: format 7's effects, characteristics, states with their icons and spells
//! with their levels, then the breeds' spells and the monsters' (the owner, 2026-11-30, `docs/data.md`). The fight workstream derives from them
//! what each spell does; this module only reads the tables and refuses a folder whose references break.

mod breed_spells;
mod challenges;
mod effects;
mod spells;
mod states;

use std::path::Path;

pub use breed_spells::{SpellBomb, SpellBombWall, SpellVariant};
pub use challenges::Challenge;
pub use effects::{Characteristic, Effect};
pub use spells::Spell;
pub use states::{SpellState, StateIcons};

use super::DataError;
use super::items::unique;
use super::manifest::Manifest;

/// The fight's tables of a data folder, each in order of id.
#[derive(Debug, Clone, PartialEq)]
pub struct FightTables {
    pub effects: Vec<Effect>,
    pub characteristics: Vec<Characteristic>,
    pub states: Vec<SpellState>,
    pub spells: Vec<Spell>,
    /// The breeds' spells in pairs, whose icons the folder holds at [`breed_spells::icon_file`].
    pub variants: Vec<SpellVariant>,
    pub bombs: Vec<SpellBomb>,
    pub bomb_walls: Vec<SpellBombWall>,
    /// The fights' challenges.
    pub challenges: Vec<Challenge>,
    /// The states' icons the folder holds, whose files [`StateIcons::file`] gives.
    pub state_icons: StateIcons,
}

impl FightTables {
    /// Reads the tables that `manifest` lists in `folder`, refusing them when an id is held twice or an effect's
    /// opposite is missing, or a level's effect is an effect the folder lacks or its uid is held twice. A state may name
    /// an icon the folder lacks, and a spell level: on 3.7.14.18, 124 states name an icon and 2 a level the client lacks.
    pub fn load(folder: &Path, manifest: &Manifest) -> Result<Self, DataError> {
        Self {
            effects: manifest.read(folder, "effects")?,
            characteristics: manifest.read(folder, "characteristics")?,
            states: manifest.read(folder, "states")?,
            spells: manifest.read(folder, "spells")?,
            variants: manifest.read(folder, "spell-variants")?,
            bombs: manifest.read(folder, "spell-bombs")?,
            bomb_walls: manifest.read(folder, "spell-bomb-walls")?,
            challenges: manifest.read(folder, "challenges")?,
            state_icons: StateIcons::listed(manifest),
        }
        .checked()
        .and_then(|tables| {
            breed_spells::check(&tables.variants, &tables.spells, manifest)?;
            Ok(tables)
        })
    }

    fn checked(self) -> Result<Self, DataError> {
        let effects = unique("effects", self.effects.iter().map(|effect| effect.id))?;
        unique(
            "characteristics",
            self.characteristics.iter().map(|characteristic| characteristic.id),
        )?;
        unique("states", self.states.iter().map(|state| state.id))?;
        unique("spells", self.spells.iter().map(|spell| spell.id))?;
        unique("spell variants", self.variants.iter().map(|variant| variant.id))?;
        unique("spell bombs", self.bombs.iter().map(|bomb| bomb.id))?;
        unique("spell bomb walls", self.bomb_walls.iter().map(|wall| wall.id))?;
        unique("challenges", self.challenges.iter().map(|challenge| challenge.id))?;
        unique(
            "spell levels",
            self.spells
                .iter()
                .flat_map(|spell| spell.levels.iter().map(|level| level.id)),
        )?;
        let cast = self
            .spells
            .iter()
            .flat_map(|spell| &spell.levels)
            .flat_map(|level| level.effects.iter().chain(&level.critical_effects));
        unique("spell levels' effects", cast.clone().map(|effect| effect.uid))?;
        if let Some(effect) = cast.into_iter().find(|effect| !effects.contains(&effect.effect_id)) {
            return Err(DataError::Reference {
                record: format!("a level's effect {}", effect.uid),
                field: "effectId",
                target: effect.effect_id,
            });
        }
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
    use breed_spells::icon_file;
    use effects::Operator;
    use spells::{EffectFlag, SpellFlag, SpellLevelFlag, ZoneShape};
    use states::StateFlag;

    // The extractor's own tests write these files byte for byte (tools/extractor/tests/Effects/).
    const EFFECTS: &str = include_str!("../../../../tools/extractor/tests/fixtures/effects/effects.json");
    const CHARACTERISTICS: &str =
        include_str!("../../../../tools/extractor/tests/fixtures/effects/characteristics.json");
    const STATES: &str = include_str!("../../../../tools/extractor/tests/fixtures/states/states.json");
    const SPELLS: &str = include_str!("../../../../tools/extractor/tests/fixtures/spells/spells.json");
    const VARIANTS: &str = include_str!("../../../../tools/extractor/tests/fixtures/breeds/spell-variants.json");
    const BOMBS: &str = include_str!("../../../../tools/extractor/tests/fixtures/breeds/spell-bombs.json");
    const WALLS: &str = include_str!("../../../../tools/extractor/tests/fixtures/breeds/spell-bomb-walls.json");
    const CHALLENGES: &str = include_str!("../../../../tools/extractor/tests/fixtures/challenges/challenges.json");

    fn read<T: serde::de::DeserializeOwned>(text: &str) -> Vec<T> {
        serde_json::from_str(text).unwrap_or_else(|error| panic!("{error}"))
    }

    fn fixtures() -> FightTables {
        FightTables {
            effects: read(EFFECTS),
            characteristics: read(CHARACTERISTICS),
            states: read(STATES),
            spells: read(SPELLS),
            variants: read(VARIANTS),
            bombs: read(BOMBS),
            bomb_walls: read(WALLS),
            challenges: read(CHALLENGES),
            state_icons: StateIcons::default(),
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
    fn reads_the_states_the_extractor_writes() {
        let tables = fixtures().checked().unwrap_or_else(|error| panic!("{error}"));
        let heavy = &tables.states[0];
        assert_eq!(heavy.name.fr, "Pesanteur");
        assert_eq!(
            heavy.flags,
            [
                StateFlag::CantBeMoved,
                StateFlag::CantSwitchPosition,
                StateFlag::DisplayTurnRemaining
            ]
        );
        assert_eq!(
            (heavy.effects[0].id, heavy.icon.as_deref()),
            (18, Some("stateImmobilization"))
        );
        let drunk = &tables.states[1];
        assert_eq!(
            (&drunk.description, &drunk.icon, drunk.spell_level_id),
            (&None, &None, Some(14523))
        );
    }

    #[test]
    fn finds_a_states_icon_ignoring_case_and_none_the_folder_lacks() {
        let text = r#"{"format":7,"build":"0","extractor":"0","tables":[
            {"name":"icons/states/stateImmobilization","path":"icons/states/stateImmobilization.png","sha256":"00"},
            {"name":"icons/states/stateEte","path":"icons/states/other.png","sha256":"00"}]}"#;
        let manifest = Manifest::parse(text).unwrap_or_else(|error| panic!("{error}"));
        let icons = StateIcons::listed(&manifest);
        let mut state = fixtures().states.remove(0);
        assert_eq!(icons.file(&state), Some("icons/states/stateImmobilization.png"));
        state.icon = Some("StateImmobilization".to_owned());
        assert_eq!(icons.file(&state), Some("icons/states/stateImmobilization.png"));
        for lacking in ["10068", "stateEte"] {
            state.icon = Some(lacking.to_owned());
            assert_eq!(icons.file(&state), None);
        }
        state.icon = None;
        assert_eq!(icons.file(&state), None);
    }

    #[test]
    fn reads_the_spells_and_their_levels_the_extractor_writes() {
        let tables = fixtures().checked().unwrap_or_else(|error| panic!("{error}"));
        let pression = &tables.spells[0];
        assert_eq!(pression.name.as_ref().map(|name| name.fr.as_str()), Some("Pression"));
        assert_eq!(
            (pression.flags.as_slice(), pression.icon_id),
            ([SpellFlag::VerboseCast].as_slice(), 201)
        );
        let [first, second] = pression.levels.as_slice() else {
            panic!("Pression has two levels in the fixture");
        };
        assert_eq!((first.ap_cost, first.min_range, first.range), (4, 1, 2));
        assert_eq!(
            first.flags,
            [SpellLevelFlag::CastTestLos, SpellLevelFlag::PlayAnimation]
        );
        assert_eq!(
            (
                second.max_cast_per_turn,
                second.initial_cooldown,
                second.min_player_level
            ),
            (2, -1, 100)
        );
        assert_eq!(
            (second.states_criterion.as_deref(), second.ignore_prison_glyph),
            (Some("HS=7105|HS=7106"), true)
        );
        assert_eq!(tables.spells[1].name, None);
        let air = &first.effects[0];
        assert_eq!(
            (air.uid, air.effect_id, air.dice_num, air.dice_side),
            (2776, 96, 13, 18)
        );
        assert_eq!(air.flags, [EffectFlag::VisibleInTooltip, EffectFlag::VisibleInFightLog]);
        assert_eq!(
            (air.zone.shape, air.zone.size, air.zone.forced_direction),
            (ZoneShape::Cross, 1, -1)
        );
        assert_eq!(first.critical_effects[0].zone.shape, ZoneShape::Point);
        let loss = &second.effects[0];
        assert_eq!((loss.duration, loss.random, loss.triggers.as_str()), (-1, 33.5, "I|TB"));
        assert_eq!(
            (loss.zone.shape, loss.zone.cells.as_slice()),
            (ZoneShape::Custom, [12, 559].as_slice())
        );
        assert_eq!(second.critical_effects, []);
    }

    #[test]
    fn refuses_a_levels_effect_the_folder_lacks_or_an_unknown_shape() {
        let mut lacking = fixtures();
        lacking.effects.retain(|effect| effect.id != 96);
        assert!(matches!(
            lacking.checked(),
            Err(DataError::Reference {
                field: "effectId",
                target: 96,
                ..
            })
        ));
        let unknown = SPELLS.replace("\"cross\"", "\"spiral\"");
        assert!(serde_json::from_str::<Vec<Spell>>(&unknown).is_err());
        let unknown = SPELLS.replace("\"visibleInFightLog\"", "\"visibleInFightlog\"");
        assert!(serde_json::from_str::<Vec<Spell>>(&unknown).is_err());
    }

    #[test]
    fn refuses_a_spell_or_level_flag_it_does_not_know() {
        for (known, unknown) in [
            ("\"verboseCast\"", "\"silentCast\""),
            ("\"castInLine\"", "\"castInCircle\""),
        ] {
            let text = SPELLS.replace(known, unknown);
            assert!(serde_json::from_str::<Vec<Spell>>(&text).is_err());
        }
    }

    #[test]
    fn reads_the_breeds_spells_the_extractor_writes() {
        let tables = fixtures().checked().unwrap_or_else(|error| panic!("{error}"));
        let variant = &tables.variants[0];
        assert_eq!((variant.breed_id, variant.spell_ids), (8, [201, 32763]));
        assert_eq!((tables.bombs[0].id, tables.bombs[0].wall_id), (3112, 2));
        assert_eq!(
            (tables.bomb_walls[0].spell_id, tables.bomb_walls[0].linear),
            (13458, true)
        );
        let pression = &tables.spells[0];
        assert_eq!(
            pression.description.as_ref().map(|text| text.fr.as_str()),
            Some("Occasionne des dommages Terre.")
        );
        assert_eq!(icon_file(pression), "icons/spells/201.png");
    }

    fn icons(names: &[&str]) -> Manifest {
        let tables: Vec<String> = names
            .iter()
            .map(|name| format!(r#"{{"name":"icons/spells/{name}","path":"icons/spells/{name}.png","sha256":"00"}}"#))
            .collect();
        let text = format!(
            r#"{{"format":7,"build":"0","extractor":"0","tables":[{}]}}"#,
            tables.join(",")
        );
        Manifest::parse(&text).unwrap_or_else(|error| panic!("{error}"))
    }

    #[test]
    fn refuses_a_variants_spell_lacking_twice_or_without_its_icon() {
        let tables = fixtures();
        assert!(breed_spells::check(&tables.variants, &tables.spells, &icons(&["201", "0"])).is_ok());
        assert!(matches!(
            breed_spells::check(&tables.variants, &tables.spells, &icons(&["201"])),
            Err(DataError::MissingTable(name)) if name == "icons/spells/0"
        ));
        let mut lacking = tables.variants.clone();
        lacking[0].spell_ids[1] = 413;
        assert!(matches!(
            breed_spells::check(&lacking, &tables.spells, &icons(&["201", "0"])),
            Err(DataError::Reference {
                field: "spellIds",
                target: 413,
                ..
            })
        ));
        let mut twice = tables.variants.clone();
        twice[0].spell_ids[1] = 201;
        assert!(matches!(
            breed_spells::check(&twice, &tables.spells, &icons(&["201", "0"])),
            Err(DataError::Duplicate {
                table: "spell variants' spells",
                id: 201
            })
        ));
    }

    #[test]
    fn refuses_a_state_flag_it_does_not_know() {
        let unknown = STATES.replace("\"cantBeMoved\"", "\"canFly\"");
        assert!(serde_json::from_str::<Vec<SpellState>>(&unknown).is_err());
    }

    #[test]
    fn refuses_an_operator_it_does_not_know() {
        let unknown = EFFECTS.replace(r#""operator":"+""#, r#""operator":"*""#);
        assert!(serde_json::from_str::<Vec<Effect>>(&unknown).is_err());
    }

    #[test]
    fn reads_the_challenges_the_extractor_writes() {
        let tables = fixtures().checked().unwrap_or_else(|error| panic!("{error}"));
        let first = &tables.challenges[0];
        assert_eq!(
            (
                first.completion_criterion.as_str(),
                first.activation_criterion.as_deref()
            ),
            ("TM=1,0", Some("GL>4,0"))
        );
        assert_eq!(
            (first.incompatible_ids.as_slice(), first.target_monster_id),
            ([2, 805].as_slice(), None)
        );
        assert_eq!(
            (tables.challenges[1].category_id, tables.challenges[1].target_monster_id),
            (9, Some(47))
        );
        let mut twice = fixtures();
        twice.challenges[1].id = 1;
        assert!(matches!(
            twice.checked(),
            Err(DataError::Duplicate {
                table: "challenges",
                id: 1
            })
        ));
    }

    #[test]
    fn refuses_a_breeds_spells_id_held_twice() {
        let mut twice = fixtures();
        twice.variants.push(twice.variants[0].clone());
        assert!(matches!(
            twice.checked(),
            Err(DataError::Duplicate {
                table: "spell variants",
                id: 33
            })
        ));
        let mut twice = fixtures();
        twice.bombs.push(twice.bombs[0].clone());
        assert!(matches!(
            twice.checked(),
            Err(DataError::Duplicate {
                table: "spell bombs",
                id: 3112
            })
        ));
        let mut twice = fixtures();
        twice.bomb_walls.push(twice.bomb_walls[0].clone());
        assert!(matches!(
            twice.checked(),
            Err(DataError::Duplicate {
                table: "spell bomb walls",
                id: 2
            })
        ));
    }

    #[test]
    fn refuses_a_missing_opposite_or_an_id_held_twice() {
        let mut lacking = fixtures();
        lacking.effects.remove(2);
        // The spells' fixture casts effect 168 too: without them, only the opposite is missing.
        lacking.spells.clear();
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
        let mut twice = fixtures();
        twice.states[1].id = 7;
        assert!(matches!(
            twice.checked(),
            Err(DataError::Duplicate { table: "states", id: 7 })
        ));
        let mut twice = fixtures();
        twice.spells[1].id = 201;
        assert!(matches!(
            twice.checked(),
            Err(DataError::Duplicate {
                table: "spells",
                id: 201
            })
        ));
        let mut twice = fixtures();
        twice.spells[0].levels[1].effects[0].uid = 2776;
        assert!(matches!(
            twice.checked(),
            Err(DataError::Duplicate {
                table: "spell levels' effects",
                id: 2776
            })
        ));
        let mut twice = fixtures();
        twice.spells[1].levels[0].id = 1001;
        assert!(matches!(
            twice.checked(),
            Err(DataError::Duplicate {
                table: "spell levels",
                id: 1001
            })
        ));
    }
}
