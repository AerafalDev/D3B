//! The bot: what the player tells it, as Unreal-like blueprints that characters run (`docs/bot.md`, ADR 0014). A
//! blueprint is read from its JSON file and written back here (ADR 0015), and checked for the problems that keep it
//! from running, against the catalogue of the nodes it may hold, one file per family (`catalogue/`). The player's files
//! are `storage`'s; the runtime, one behaviour per kind (ADR 0017), is `run`.

mod blocks;
mod blueprint;
mod catalogue;
mod copy;
mod edit;
mod given;
mod group;
mod json;
mod pins;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "D3B's default blueprints read their ranges from step (v2.10)'s next PRs: Récolte and the five harvest blueprints, then Combat"
    )
)]
mod places;
mod problems;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        unused_imports,
        reason = "step 4's Play runs it, from one actor per character (ADR 0017)"
    )
)]
pub(crate) mod run;
mod schema;
mod variable;

pub(crate) use blocks::{held_in, keeps, reserved};
pub(crate) use blueprint::{Blueprint, Does, End, Graph, Id, Mode, Node, Options, Parameter, Wire};
pub(crate) use catalogue::{Carries, Family, Side, Takes, kind};
pub(crate) use copy::{Texts, copy, id_for};
pub(crate) use edit::{Edit, Refusal, choices, edit};
pub(crate) use given::{given, is_given};
#[cfg(test)]
pub(crate) use json::tests::HARVEST;
pub(crate) use json::{ReadError, read, write};
pub(crate) use pins::{NodePin, pins};
pub(crate) use problems::{Problem, problems};
pub(crate) use variable::{Type, ValueType, Variable, carried};
