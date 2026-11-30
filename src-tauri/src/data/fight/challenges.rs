//! The fights' challenges and what each asks, by the client's criteria.
//!
//! The client's `ChallengeData` (measured on 3.7.14.18 for format 7, `docs/data.md`; `main:docs/client.md`,
//! "Challenges", D466, D497): what the fight's AI plays for. Reading a criterion is the fight workstream's.

use serde::Deserialize;

use super::super::text::Text;

/// A challenge, such as Zombie or Statue.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Challenge {
    pub id: i32,
    pub name: Text,
    /// What it asks, the client's template of its text.
    pub description: Text,
    /// Its category: 1 a fight's own, 3 and 17 a dungeon's, 9 a boss's version of one.
    pub category_id: i32,
    /// The challenges it excludes, as the client writes them: 80 of 3.7.14.18's name one it lacks, not checked.
    pub incompatible_ids: Vec<i32>,
    /// The client's criterion it is won by, such as `TM=1,0`.
    pub completion_criterion: String,
    /// The client's criterion it is offered on, such as `GL>4,0`, or `None` (25).
    pub activation_criterion: Option<String>,
    /// The monster it names (713 challenges; 3 name one the folder lacks, not checked).
    pub target_monster_id: Option<i32>,
}
