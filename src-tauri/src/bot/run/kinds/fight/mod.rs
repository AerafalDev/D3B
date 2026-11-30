//! The behaviours of the fights' kinds (`catalogue/fight.rs`): the fight workstream's own folder, so that its kinds
//! never touch another workstream's files (the owner, 2026-11-30). None yet: a fight's kind refuses its blueprint until
//! its PR brings it, as every kind does.

use super::super::behaviour::Behaviour;

/// The behaviour of `kind`, when it is a fight's.
pub(super) fn behaviour(kind: &str) -> Option<&'static dyn Behaviour> {
    let _ = kind;
    None
}
