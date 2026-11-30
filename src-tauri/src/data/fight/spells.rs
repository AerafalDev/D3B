//! The spells, a breed's or a monster's, with their levels' rules of casting.
//!
//! The client's `SpellData` and `SpellLevelData` (measured on 3.7.14.18 for format 7, `docs/data.md`): what a fighter
//! can cast, at what cost, range and rhythm. A level is held inside its spell, grade 1 first; the levels no spell lists
//! are not in the folder. Their effects come with format 7's next step.

use serde::Deserialize;

use super::super::text::Text;

/// A spell, such as the Iop's Pression or a Bouftou's bite.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Spell {
    pub id: i32,
    /// Its name, or `None` for the one spell naming none (32,763 on 3.7.14.18).
    pub name: Option<Text>,
    pub flags: Vec<SpellFlag>,
    /// Its icon's number, the client's `sort_<iconId>`.
    pub icon_id: i32,
    /// Its levels, grade 1 first: 1 to 35, one on most spells.
    pub levels: Vec<SpellLevel>,
}

/// A bit of the client's `SpellFlags`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SpellFlag {
    VerboseCast,
    /// Cast whatever the summons' limit (20 spells).
    BypassSummoningLimit,
    CanAlwaysTriggerSpells,
    HideCastConditions,
}

/// A level of a spell: its grade's rules of casting.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpellLevel {
    /// Its id, which the server and the states name.
    pub id: i32,
    pub ap_cost: i32,
    pub min_range: i32,
    pub range: i32,
    /// Its chance of a critical hit in percent; 0 for none, -1 on one level.
    pub critical_hit_probability: i32,
    /// How many of its effects a target may hold at once; 0 or -1 for no limit.
    pub max_stack: i32,
    /// Its casts a turn; 0 or -1 for no limit.
    pub max_cast_per_turn: i32,
    /// Its casts a turn on one target; 0 for no limit.
    pub max_cast_per_target: i32,
    /// Its casts a turn by all the fighters of a side.
    pub max_global_cast_per_turn: i32,
    /// Its casts a turn on one target by all the fighters of a side.
    pub max_global_cast_per_target: i32,
    /// The turns between two casts.
    pub min_cast_interval: i32,
    /// The turns before its first cast.
    pub initial_cooldown: i32,
    /// The turns before any fighter of the side casts it again.
    pub global_cooldown: i32,
    /// The least level of a character to cast it.
    pub min_player_level: i32,
    /// The client's criterion on the caster's states, such as `HS=7105|HS=7106`, or `None`: the fight workstream's to
    /// read.
    pub states_criterion: Option<String>,
    /// Whether it is cast through a prison glyph (58 levels).
    pub ignore_prison_glyph: bool,
    pub flags: Vec<SpellLevelFlag>,
}

/// A bit of the client's `SpellLevelFlags`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SpellLevelFlag {
    CastInLine,
    CastInDiagonal,
    /// Cast only where the caster sees the cell.
    CastTestLos,
    NeedFreeCell,
    NeedTakenCell,
    NeedFreeTrapCell,
    /// Its range grows with the caster's range bonus.
    RangeCanBeBoosted,
    HideEffects,
    Hidden,
    PlayAnimation,
    NeedVisibleEntity,
    NeedCellWithoutPortal,
    PortalProjectionForbidden,
    ProportionalDiagonal,
}
