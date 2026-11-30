//! The behaviour of each kind of the catalogue that can run, by kind id (ADR 0017): a kind without one refuses its
//! blueprint until its PR brings it, so v2's kinds plug in here without touching the engine.

mod actions;
mod events;
mod fight;
mod flow;
mod functions;
mod loops;
mod memory;
mod queries;
mod values;
mod waits;

#[cfg(test)]
mod tests;

use super::behaviour::Behaviour;

/// The behaviour of `kind`, if this version runs it: each family's file answers for its own kinds, and the fights' for
/// every fight's kind (the owner, 2026-11-30).
pub(super) fn behaviour(kind: &str) -> Option<&'static dyn Behaviour> {
    events::behaviour(kind)
        .or_else(|| actions::behaviour(kind))
        .or_else(|| flow::behaviour(kind))
        .or_else(|| waits::behaviour(kind))
        .or_else(|| loops::behaviour(kind))
        .or_else(|| memory::behaviour(kind))
        .or_else(|| queries::behaviour(kind))
        .or_else(|| functions::behaviour(kind))
        .or_else(|| values::behaviour(kind))
        .or_else(|| fight::behaviour(kind))
}
