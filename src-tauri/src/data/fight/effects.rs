//! The effects and the characteristics: what a spell, a state or an item does, and to which of a fighter's numbers.
//!
//! The client's `EffectData` and `CharacteristicData` (measured on 3.7.14.18 for format 7, `docs/data.md`). An effect
//! keeps the name of its `ActionId` (ADR 0010), so that the fight workstream classes each spell by what it does
//! (damage, heal, boost, summon, a state set) for the fight AI's settings.

use serde::Deserialize;

use super::super::text::Text;

/// An effect, such as a blow's water damage or a boost of action points.
#[expect(
    clippy::struct_excessive_bools,
    reason = "the client's own flags of an effect, read as it writes them"
)]
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Effect {
    /// Its id, which a spell's level names: the client's `ActionId`.
    pub id: i32,
    /// The name of its `ActionId` in camelCase, such as `characterLifePointsLostFromWater`, or `None` for the 4 effects
    /// the client's code does not name (2048 and 4074 to 4076 on 3.7.14.18).
    pub action: Option<String>,
    /// The client's template of its text, such as `#1{~1~2 à }#2 (dommages Eau)`, or `None` (27 effects).
    pub description: Option<Text>,
    /// The characteristic it changes, as the client writes it: 0 is the hit points, and also what the effects that change
    /// no characteristic name (671 of 884 effects name 0, 501 have no operator).
    /// Six effects name a characteristic the client lacks (38, 197 and 200 on 3.7.14.18), so it is not checked.
    pub characteristic_id: i32,
    pub operator: Option<Operator>,
    pub category_id: i32,
    /// Its element, 0 neutral to 5, or -1 for none.
    pub element_id: i32,
    /// 1 for a bonus, -1 for a malus, 0 for neither.
    pub bonus_type: i8,
    pub boost: bool,
    pub active: bool,
    pub use_in_fight: bool,
    pub in_percent: bool,
    /// The client's order of effects in a list, lower first.
    pub priority: i32,
    /// How much the client weighs one point of it against others, such as 2 for a damage point.
    pub power_rate: f32,
    /// The effect that undoes it.
    pub opposite_id: Option<i32>,
}

/// How an effect changes its characteristic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Operator {
    #[serde(rename = "+")]
    Add,
    #[serde(rename = "-")]
    Remove,
    #[serde(rename = "/")]
    Divide,
}

/// A characteristic a fighter has and an effect changes, such as the action points.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Characteristic {
    pub id: i32,
    /// The name the client's code gives it, such as `actionPoints`: unique, and in no language.
    pub keyword: String,
    /// Its name, or `None` where a language lacks it (characteristics 17 and 109 on 3.7.14.18).
    pub name: Option<Text>,
    pub category_id: i32,
}
