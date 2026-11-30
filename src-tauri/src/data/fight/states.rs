//! The states a fighter is in, such as Pesanteur or a Pandawa's Saoul, and their icons.
//!
//! The client's `SpellStateData` (measured on 3.7.14.18 for format 7, `docs/data.md`): what the fight's AI weighs
//! (whether a state makes a fighter invulnerable, immovable, unable to cast) and what the fight's settings show. The
//! icons are the 391 textures of the client's states' bundle, `icons/states/<name>.png`, at 32 px.

use std::collections::HashMap;

use serde::Deserialize;

use super::super::manifest::Manifest;
use super::super::text::Text;

/// The folder of the states' icons, as the manifest's names and paths start.
const ICONS: &str = "icons/states/";

/// A state a fighter is in.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpellState {
    /// Its id, which spells' effects and criteria name.
    pub id: i32,
    pub name: Text,
    /// Its description, or `None` for none (4,317 states).
    pub description: Option<Text>,
    pub flags: Vec<StateFlag>,
    /// The kinds of what it does, as the client lists them for its tooltip.
    pub effects: Vec<StateEffect>,
    /// The name of its icon as the client writes it, such as `stateImmobilization`, or `None`. 124 of the 1,112 states
    /// naming one name an icon the client lacks, such as `10068` or `0` (3.7.14.18): [`StateIcons::file`] finds none.
    pub icon: Option<String>,
    /// The spell level it names (206 states).
    pub spell_level_id: Option<i32>,
}

/// A flag of a state, the client's field of `SpellStateData` of that name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StateFlag {
    PreventsSpellCast,
    PreventsFight,
    /// Not shown to the players (3,031 states).
    IsSilent,
    CantBeMoved,
    CantBePushed,
    CantDealDamage,
    Invulnerable,
    InvulnerableMelee,
    InvulnerableRange,
    CantSwitchPosition,
    Incurable,
    CantTackle,
    CantBeTackled,
    DisplayTurnRemaining,
    IsMainState,
}

/// A kind of what a state does, such as being invisible, with its name.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StateEffect {
    pub id: i32,
    pub name: Text,
}

/// The states' icons a data folder holds, by their name ignoring case.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StateIcons {
    /// Each icon's file, relative to the data folder, by its name in lower case.
    files: HashMap<String, String>,
}

impl StateIcons {
    /// The icons that `manifest` lists under `icons/states/`.
    pub fn listed(manifest: &Manifest) -> Self {
        let files = manifest
            .tables
            .iter()
            .filter_map(|table| {
                let name = table.name.strip_prefix(ICONS)?;
                (table.path == format!("{}.png", table.name)).then(|| (name.to_ascii_lowercase(), table.path.clone()))
            })
            .collect();
        Self { files }
    }

    /// The file of `state`'s icon, relative to the data folder, or `None` when it names none the folder holds. The
    /// name is found ignoring case: 7 states name theirs in another case than its texture, such as `StateEte` for
    /// `stateEte` (3.7.14.18; that the client finds them so is inferred, not measured).
    pub fn file(&self, state: &SpellState) -> Option<&str> {
        let icon = state.icon.as_deref()?;
        self.files.get(&icon.to_ascii_lowercase()).map(String::as_str)
    }
}
