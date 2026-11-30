//! Progress toward an action's goal (B7, the owner, 2026-11-30). ADR 0022's watchdog sees a run that sends nothing; a
//! run that sends without getting anywhere it does not: the C# version toured a mine 58 times without a harvest (its
//! D488). So each action with a goal measures it, and one that has not come closer to it for [`LONGEST`] fails with
//! [`STALLED`], which blocks the run unless its Failed is wired. A map change alone is never progress: a loop of empty
//! maps fails too. A blueprint of the player's own turning round on purpose is not judged, only the actions' goals.

use std::time::{Duration, Instant};

use serde_json::Value;

use super::super::super::behaviour::{Cx, Resume};
use crate::game::Context;

/// The longest an action goes without coming closer to its goal (the owner, 2026-11-30): a tour waiting for regrowth
/// fits, an hour of empty tours does not.
pub(crate) const LONGEST: Duration = Duration::from_mins(15);

/// Why an action fails when it has stalled: an id the interface words, as [`super::unseen`]'s.
pub(crate) const STALLED: &str = "no_progress_for_15_min";

/// Where an action stands toward its goal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Toward {
    /// It came closer within [`LONGEST`]: it is judged again by this moment at the latest.
    Moving {
        judged_by: Instant,
    },
    Stalled,
}

/// Judges the goal `measure` measures, higher being closer, in the node's slot: its best seen and when it was reached.
/// The flow coming in (again, after an interruption or a pause) starts the count over, and so does a fight, whose loot
/// comes at its end and whose length is the monsters', not the action's; a measure not seen is no progress.
pub(crate) fn toward(cx: &mut Cx<'_>, resume: &Resume, measure: Option<i64>) -> Toward {
    let now = cx.now();
    let fighting = cx.view().context == Some(Context::Fight);
    let slot = cx.slot();
    let best = slot.value.as_ref().and_then(Value::as_i64);
    let entered = matches!(resume, Resume::Enter { .. }) || fighting || slot.at.is_none();
    if entered || measure.is_some_and(|measure| best.is_none_or(|best| measure > best)) {
        slot.at = Some(now);
        slot.value = measure.map(Value::from);
    }
    let since = slot.at.unwrap_or(now);
    if now.saturating_duration_since(since) >= LONGEST {
        Toward::Stalled
    } else {
        Toward::Moving {
            judged_by: since + LONGEST,
        }
    }
}
