//! The bot's commands and events (ADR 0029: this folder is the bot workstream's): a character's run played, paused and
//! stopped from its tab, each change of its status, its History, and its bug report.

pub(crate) mod history;
mod memory;
pub(crate) mod report;
pub(crate) mod run;
