//! The blocks of settings (ADR 0060): bank, travel, care, fight conduct, each declared once here with its settings'
//! ids, types, defaults and bounds, so that every blueprint holding one says it alike. A blueprint holds a block by
//! declaring its settings as variables, as any other: the file format does not change. Rust holds ids only: a block's
//! and its settings' words are the interface's, `blocks.<block>.name` and `blocks.settings.<setting>` in
//! `locales/<language>/blocks.json`, one setting id naming one setting across every block. A block joins with the first
//! action that needs it.

use serde_json::{Value, json};

use super::variable::{Shape, Type, ValueType, Variable};

/// One setting of a block: what a blueprint's variable of the same id must be.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Setting {
    pub(crate) id: &'static str,
    pub(crate) value_type: ValueType,
    /// Its default, as the variable's JSON writes it.
    pub(crate) default: fn() -> Value,
    pub(crate) bounds: Option<[i64; 2]>,
    /// Under « Avancé », folded while it holds its default (ADR 0060's budget).
    pub(crate) advanced: bool,
}

/// A block: its id, and its settings in the order every blueprint lists them.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Block {
    pub(crate) id: &'static str,
    pub(crate) settings: &'static [Setting],
}

/// The bank: past a share of the pods, go to a bank and deposit all but what is kept (`docs/bot.md`, "Banking").
const BANK: Block = Block {
    id: "bank",
    settings: &[
        Setting {
            id: "pods",
            value_type: ValueType::Percentage,
            default: || json!(90),
            bounds: Some([10, 100]),
            advanced: false,
        },
        Setting {
            id: "bank",
            value_type: ValueType::Bank,
            default: || json!("nearest"),
            bounds: None,
            advanced: false,
        },
        Setting {
            id: "keep",
            value_type: ValueType::Items,
            default: || json!("none"),
            bounds: None,
            advanced: false,
        },
    ],
};

/// Every block, in the order a character's tab shows them.
pub(crate) const BLOCKS: &[Block] = &[BANK];

/// The block and the setting a variable stands for, by its id: `None` for a blueprint's own variable.
pub(crate) fn setting_of(variable: &Variable) -> Option<(&'static Block, &'static Setting)> {
    BLOCKS.iter().find_map(|block| {
        let setting = block.settings.iter().find(|setting| setting.id == variable.id.0)?;
        Some((block, setting))
    })
}

/// Whether `variable` names a block's setting without being it: a problem (`NotTheBlocks`), and the character's value
/// under its id is the block's, dormant, not this variable's.
pub(crate) fn reserved(variable: &Variable) -> bool {
    setting_of(variable).is_some_and(|(_, setting)| !conforms(variable, setting))
}

/// Whether `variable` is its block's setting exactly: its type, default and bounds, set per character, one value.
pub(crate) fn conforms(variable: &Variable, setting: &Setting) -> bool {
    variable.value_type == setting.value_type
        && variable.default == (setting.default)()
        && variable.bounds == setting.bounds
        && variable.per_character
        && !variable.list
        && !variable.ranges
        && !variable.memory
}

/// The block and setting `variable` stands for in `variables`, a blueprint's: only when the blueprint holds that block
/// whole, each of its settings exactly as the catalogue declares it; a block's setting changed is a problem
/// (`NotTheBlocks`), and a blueprint holding part of a block shows it as its own settings.
pub(crate) fn held_in(variables: &[Variable], variable: &Variable) -> Option<(&'static Block, &'static Setting)> {
    let (block, setting) = setting_of(variable)?;
    let whole = block.settings.iter().all(|setting| {
        variables
            .iter()
            .any(|variable| variable.id.0 == setting.id && conforms(variable, setting))
    });
    whole.then_some((block, setting))
}

/// Whether a character keeps `value` under `id` as a block's setting (ADR 0060): the block's keys are the character's,
/// kept, dormant, while its blueprint holds no variable taking them, to come back with one that does. A value the block
/// would refuse, or its default, is no value of the character's own.
pub(crate) fn keeps(id: &str, value: &Value) -> bool {
    let Some(setting) = BLOCKS
        .iter()
        .flat_map(|block| block.settings)
        .find(|setting| setting.id == id)
    else {
        return false;
    };
    let within = setting
        .bounds
        .is_none_or(|[smallest, largest]| value.as_i64().is_none_or(|whole| (smallest..=largest).contains(&whole)));
    let holds = Type::new(setting.value_type, Shape::new(false, false)).holds(value);
    !value.is_null() && holds && within && *value != (setting.default)()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::bot::given::{given, locales};

    /// Each setting's meaning as players set it, its id, type and bounds, and whether it is retired. Changing one here
    /// means changing what a character's stored value says: the setting takes a new id instead, and the old entry stays,
    /// retired, so that its id is never used again (ADR 0060).
    const MEANINGS: &[(&str, ValueType, Option<[i64; 2]>, bool)] = &[
        ("pods", ValueType::Percentage, Some([10, 100]), false),
        ("bank", ValueType::Bank, None, false),
        ("keep", ValueType::Items, None, false),
    ];

    /// The ids among `ids` that a retired meaning holds.
    fn reused<'a>(meanings: &[(&str, ValueType, Option<[i64; 2]>, bool)], ids: &[&'a str]) -> Vec<&'a str> {
        let retired = |id: &str| meanings.iter().any(|(old, _, _, gone)| *gone && *old == id);
        ids.iter().copied().filter(|id| retired(id)).collect()
    }

    #[test]
    fn a_settings_meaning_stays_with_its_id() {
        let declared: Vec<_> = BLOCKS
            .iter()
            .flat_map(|block| block.settings)
            .map(|setting| (setting.id, setting.value_type, setting.bounds, false))
            .collect();
        let live: Vec<_> = MEANINGS.iter().copied().filter(|(_, _, _, retired)| !retired).collect();
        assert_eq!(
            declared, live,
            "a setting whose meaning changes takes a new id, its old one retired (ADR 0060)"
        );
    }

    #[test]
    fn a_retired_id_names_no_setting_again() {
        let mut ids: Vec<&str> = BLOCKS
            .iter()
            .flat_map(|block| block.settings)
            .map(|setting| setting.id)
            .collect();
        let given = given().unwrap_or_else(|error| panic!("{error}"));
        ids.extend(
            given
                .iter()
                .flat_map(|blueprint| &blueprint.variables)
                .map(|variable| variable.id.0.as_str()),
        );
        assert_eq!(reused(MEANINGS, &ids), Vec::<&str>::new());
        // Its failure case: a retired `pods` used again.
        let retired = [("pods", ValueType::Percentage, Some([10, 100]), true)];
        assert_eq!(reused(&retired, &["zone", "pods"]), ["pods"]);
    }

    /// The settings a block shows unfolded, the others under « Avancé » (ADR 0060, the owner, 2026-12-01).
    const VISIBLE_PER_BLOCK: usize = 3;
    /// The settings a blueprint shows unfolded in a character's tab, its own and its blocks' together.
    const VISIBLE_PER_BLUEPRINT: usize = 6;

    #[test]
    fn a_block_shows_at_most_its_budget_and_a_given_blueprint_at_most_its_own() {
        for block in BLOCKS {
            let visible = block.settings.iter().filter(|setting| !setting.advanced).count();
            assert!(visible <= VISIBLE_PER_BLOCK, "{}: {visible} shown", block.id);
        }
        for blueprint in given().unwrap_or_else(|error| panic!("{error}")) {
            let visible = blueprint
                .variables
                .iter()
                .filter(|variable| variable.per_character)
                .filter(|variable| held_in(&blueprint.variables, variable).is_none_or(|(_, setting)| !setting.advanced))
                .count();
            assert!(visible <= VISIBLE_PER_BLUEPRINT, "{}: {visible} shown", blueprint.id.0);
        }
    }

    #[test]
    fn a_block_keeps_a_value_it_accepts_other_than_its_default_and_nothing_else() {
        assert!(keeps("pods", &json!(70)));
        assert!(keeps("keep", &json!([289])));
        assert!(!keeps("pods", &json!(90)), "its default");
        assert!(!keeps("pods", &json!(5)), "out of its bounds");
        assert!(!keeps("bank", &json!(12)), "not a bank");
        assert!(!keeps("zone", &json!({"sub_area": 445})), "a blueprint's own");
    }

    #[test]
    fn a_setting_id_names_one_setting_across_every_block() {
        let ids: Vec<_> = BLOCKS
            .iter()
            .flat_map(|block| block.settings)
            .map(|setting| setting.id)
            .collect();
        assert_eq!(ids.len(), ids.iter().collect::<HashSet<_>>().len(), "{ids:?}");
    }

    #[test]
    fn every_given_blueprint_declares_its_blocks_as_the_catalogue_does() {
        for blueprint in given().unwrap_or_else(|error| panic!("{error}")) {
            for variable in &blueprint.variables {
                if let Some((block, setting)) = setting_of(variable) {
                    assert!(
                        conforms(variable, setting),
                        "{}: {} is not {}'s",
                        blueprint.id.0,
                        variable.id.0,
                        block.id
                    );
                }
            }
            // A block is held whole: a blueprint with one of its settings has them all, in the catalogue's order.
            for block in BLOCKS {
                let held: Vec<_> = blueprint
                    .variables
                    .iter()
                    .filter(|variable| block.settings.iter().any(|setting| setting.id == variable.id.0))
                    .map(|variable| variable.id.0.as_str())
                    .collect();
                let all: Vec<_> = block.settings.iter().map(|setting| setting.id).collect();
                assert!(held.is_empty() || held == all, "{}: {held:?}", blueprint.id.0);
            }
        }
    }

    #[test]
    fn a_variable_that_differs_from_its_setting_does_not_conform() {
        let blueprint = given()
            .unwrap_or_else(|error| panic!("{error}"))
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("D3B ships blueprints"));
        let pods = blueprint
            .variables
            .iter()
            .find(|variable| variable.id.0 == "pods")
            .unwrap_or_else(|| panic!("the bank's pods"));
        let (_, setting) = setting_of(pods).unwrap_or_else(|| panic!("pods is the bank's"));
        assert!(conforms(pods, setting));
        let mut other = pods.clone();
        other.default = json!(70);
        assert!(!conforms(&other, setting), "another default");
        let mut other = pods.clone();
        other.per_character = false;
        assert!(!conforms(&other, setting), "not per character");
    }

    #[test]
    fn a_block_is_held_only_whole_and_as_declared() {
        let blueprint = given()
            .unwrap_or_else(|error| panic!("{error}"))
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("D3B ships blueprints"));
        let held = |variables: &[Variable], id: &str| {
            let variable = variables.iter().find(|it| it.id.0 == id);
            variable
                .and_then(|variable| held_in(variables, variable))
                .map(|(block, _)| block.id)
        };
        assert_eq!(held(&blueprint.variables, "keep"), Some("bank"));
        assert_eq!(held(&blueprint.variables, "zone"), None, "a blueprint's own");
        let alone: Vec<_> = blueprint
            .variables
            .iter()
            .filter(|it| it.id.0 == "keep")
            .cloned()
            .collect();
        assert_eq!(held(&alone, "keep"), None, "one setting of the block");
        let mut changed = blueprint.variables.clone();
        for variable in changed.iter_mut().filter(|it| it.id.0 == "pods") {
            variable.default = json!(70);
        }
        assert_eq!(held(&changed, "keep"), None, "a setting changed");
    }

    #[test]
    fn every_block_and_setting_has_its_words_in_every_language() {
        let locales = locales("blocks");
        assert!(locales.len() > 1, "English and the other languages");
        let filled = |value: &Value| value.as_str().is_some_and(|text| !text.is_empty());
        for (language, words) in locales {
            for block in BLOCKS {
                assert!(filled(&words[block.id]["name"]), "{language}: {}", block.id);
                for setting in block.settings {
                    let texts = &words["settings"][setting.id];
                    assert!(
                        filled(&texts["name"]) && filled(&texts["help"]),
                        "{language}: {}",
                        setting.id
                    );
                }
            }
        }
    }
}
