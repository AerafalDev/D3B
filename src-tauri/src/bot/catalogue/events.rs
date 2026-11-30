//! What starts a flow: the game's events, and an event of mine (ADR 0016).

use super::{EventRole, Fallback, Kind, REASON, THEN, Takes, event, input};
use crate::bot::variable::ValueType::Percentage;

const MAIN: EventRole = EventRole {
    settings: false,
    once: true,
    forced: None,
};
const THRESHOLD: EventRole = EventRole {
    settings: true,
    once: false,
    forced: None,
};
const FIGHT: EventRole = EventRole {
    settings: true,
    once: true,
    forced: Some(Fallback::DefaultFight),
};
const BLOCKS: EventRole = EventRole {
    settings: false,
    once: true,
    forced: Some(Fallback::Block),
};
/// An event of mine: once per event it names, which `wiring::once_twice` counts.
const MINE: EventRole = EventRole {
    settings: true,
    once: false,
    forced: None,
};

/// This family's kinds, in the picker's order.
#[rustfmt::skip] // One kind per line reads as a table.
pub(super) const KINDS: &[Kind] = &[
    event("on_start", &[THEN], MAIN),
    event("life_below", &[THEN, input("threshold", Percentage, Some("40")), input("rearm", Percentage, Some("60"))], THRESHOLD),
    event("pods_above", &[THEN, input("threshold", Percentage, Some("90")), input("rearm", Percentage, Some("70"))], THRESHOLD),
    event("fight_starts", &[THEN], FIGHT),
    event("died", &[THEN], BLOCKS),
    event("action_failed", &[THEN, REASON], BLOCKS),
    // v2's (ADR 0016): an event of mine, a return by a named exit, and a pure function's result, its outputs its inputs.
    Kind { takes: &[Takes::Event], ..event("my_event", &[THEN], MINE) },
];
