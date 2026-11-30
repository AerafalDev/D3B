//! The spells, a breed's or a monster's, with their levels' rules of casting and their effects.
//!
//! The client's `SpellData` and `SpellLevelData` (measured on 3.7.14.18 for format 7, `docs/data.md`): what a fighter
//! can cast, at what cost, range and rhythm, and what each cast does, on which cells. A level is held inside its spell,
//! grade 1 first; the levels no spell lists are not in the folder. What an effect's dice, mask and triggers mean, and how
//! a zone covers the map, are the fight workstream's to derive.

use serde::Deserialize;

use super::super::text::Text;

/// A spell, such as the Iop's Pression or a Bouftou's bite.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Spell {
    pub id: i32,
    /// Its name, or `None` for the one spell naming none (32,763 on 3.7.14.18).
    pub name: Option<Text>,
    /// Its description for a breed's spell, which a fight's settings show; `None` for the others (the owner,
    /// 2026-11-30).
    pub description: Option<Text>,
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
#[derive(Debug, Clone, PartialEq, Deserialize)]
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
    /// Its effects, in the client's order.
    pub effects: Vec<SpellEffect>,
    /// Its effects on a critical hit, in the client's order: none on most levels.
    pub critical_effects: Vec<SpellEffect>,
}

/// An effect of a level, such as 13 to 18 air damage on a cross.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpellEffect {
    /// Its id among all the levels' effects, the client's `effectUid`.
    pub uid: i32,
    /// The effect it is, an id of `effects.json`.
    pub effect_id: i32,
    /// With `dice_side` and `value`, its numbers: the damage's least and most, or what a summon (181), a spell cast
    /// (1160, 792) or a state (950 to 952) names (`main:docs/client.md`).
    pub dice_num: i32,
    pub dice_side: i32,
    pub value: i32,
    /// The turns it lasts: 0 at once, -1 the whole fight.
    pub duration: i32,
    /// The turns before it acts.
    pub delay: i32,
    /// Its weight in a draw among the effects of its `group`, 0 for none.
    pub random: f32,
    pub group: i32,
    /// How it can be dispelled, the client's 1, 2 or 3.
    pub dispellable: i32,
    /// Whom it touches, the client's mask, such as `a,A`.
    pub target_mask: String,
    /// When it acts, the client's codes, such as `I` at once.
    pub triggers: String,
    /// Its element, 0 to 5, or -1.
    pub element_id: i32,
    /// The client's `effectTriggerDuration` (12,764 effects).
    pub trigger_duration: i32,
    pub flags: Vec<EffectFlag>,
    pub zone: SpellZone,
}

/// A bit of the client's `EffectInstanceFlags`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EffectFlag {
    VisibleInTooltip,
    VisibleInBuffUi,
    VisibleInFightLog,
    VisibleOnTerrain,
    ForClientOnly,
    Trigger,
    GroundMarkVisible,
    GroundMarkVisibleOnlyAlly,
}

/// The cells an effect touches around the cell cast on.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpellZone {
    pub shape: ZoneShape,
    /// Its size, the client's `param1`.
    pub size: i32,
    /// Its least size, the client's `param2`: a ring's hole, or a line from the caster's count.
    pub min_size: i32,
    /// The cells of a custom zone or a whole map's, by their ids (12,712 effects), or none.
    pub cells: Vec<i32>,
    /// How much the damage falls, in percent, a step from the centre.
    pub damage_decrease_step_percent: i32,
    /// Over how many steps at most the damage falls.
    pub max_damage_decrease_apply_count: i32,
    pub stop_at_target: bool,
    /// The direction it is forced in, 0 to 7, or -1.
    pub forced_direction: i32,
    pub include_carried: bool,
    pub only_in_sight_line: bool,
}

/// A zone's shape, a member of the client's `SpellZoneShape` (29, 26 of them on 3.7.14.18's effects).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ZoneShape {
    None,
    Empty,
    DiagonalCrossWithoutCenter,
    Star,
    DiagonalCross,
    DiagonalPerpendicularLine,
    DiagonalLine,
    Custom,
    WholeMapWithTheDead,
    Boomerang,
    Circle,
    Checkerboard,
    Fork,
    Square,
    OutsideCircle,
    Line,
    Regular,
    Ring,
    Point,
    CrossWithoutCenter,
    Rectangle,
    PerpendicularLine,
    HalfCircle,
    Cone,
    SquareWithoutDiagonals,
    Cross,
    OutsideComplexCircle,
    WholeMap,
    LineFromCaster,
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
