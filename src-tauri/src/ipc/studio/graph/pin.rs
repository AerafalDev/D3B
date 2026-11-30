//! A node's pins as the editor draws them: their side, what they carry and their shape.

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::bot::{self, Carries, Does, Side, ValueType};

/// A pin of a node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct PinView {
    pub id: String,
    pub side: PinSide,
    pub carries: PinCarries,
    /// A list of values (a square pin), rather than one; omitted for no.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    #[specta(optional)]
    pub list: bool,
    /// One of its kind's wildcards, typed or not: the editor checks a wire into it by its kind's types.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    #[specta(optional)]
    pub wildcard: bool,
    /// Ranges whose rows hold a value, or a list with `list`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    #[specta(optional)]
    pub ranges: bool,
    /// The value an input no wire feeds holds by default, as JSON.
    pub default: Option<String>,
}

/// Which way a pin goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum PinSide {
    In,
    Out,
}

/// What a pin carries: the flow, a value of a type, or a wildcard whose node notes no type yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum PinCarries {
    Exec,
    Bool,
    Number,
    Percentage,
    Text,
    Zone,
    Route,
    Bank,
    Items,
    Job,
    Map,
    Item,
    Duration,
    Time,
    Npc,
    Wildcard,
    /// Any value: a Text's hole.
    Any,
}

impl From<Carries> for PinCarries {
    fn from(carries: Carries) -> Self {
        match carries {
            Carries::Exec => Self::Exec,
            Carries::Wildcard(_) => Self::Wildcard,
            Carries::Any => Self::Any,
            Carries::Value(typed) => match typed.of {
                ValueType::Bool => Self::Bool,
                ValueType::Number => Self::Number,
                ValueType::Percentage => Self::Percentage,
                ValueType::Text => Self::Text,
                ValueType::Zone => Self::Zone,
                ValueType::Route => Self::Route,
                ValueType::Bank => Self::Bank,
                ValueType::Items => Self::Items,
                ValueType::Job => Self::Job,
                ValueType::Map => Self::Map,
                ValueType::Item => Self::Item,
                ValueType::Duration => Self::Duration,
                ValueType::Time => Self::Time,
                ValueType::Npc => Self::Npc,
            },
        }
    }
}

/// Whether what a pin carries is a list, and ranges.
pub(super) fn shape(carries: Carries) -> (bool, bool) {
    match carries {
        Carries::Exec | Carries::Any => (false, false),
        Carries::Value(bot::Type { shape, .. }) | Carries::Wildcard(shape) => (shape.list, shape.ranges),
    }
}

pub(super) fn pin_views(pins: Vec<bot::NodePin>, does: &Does) -> Vec<PinView> {
    let kind = match does {
        Does::Kind(kind) => bot::kind(&kind.0),
        _ => None,
    };
    let views = pins.into_iter().map(|pin| {
        let (list, ranges) = shape(pin.carries);
        let wildcard = kind.is_some_and(|kind| {
            kind.pins
                .iter()
                .any(|it| it.id == pin.id && it.side == pin.side && matches!(it.carries, Carries::Wildcard(_)))
        });
        PinView {
            wildcard,
            id: pin.id,
            side: if pin.side == Side::In {
                PinSide::In
            } else {
                PinSide::Out
            },
            carries: pin.carries.into(),
            list,
            ranges,
            default: pin.default.map(|value| value.to_string()),
        }
    });
    views.collect()
}
