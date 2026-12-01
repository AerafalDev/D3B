//! The client's reflexes and the calm gate (lessons, "The client's reflexes"): the official client is an actor of its
//! own, which answers what the server says within a measured window: it confirms a walk once arrived, asks what is on
//! a new map, draws it. A request the bot sends inside such a window races the client, which then closes or does not
//! follow what the bot started (`main` D77, D81, D85). So no act sends while a reflex is pending: [`calm`] says whether
//! the view is calm, and [`super::Running`] holds an act's requests until it is, every act alike.
//!
//! Each reflex is data, its window citing its measure; the capture replay counts its echoes inside the window.

use std::time::{Duration, Instant};

use crate::game::{Context, Heard, View};

/// A latch of the view a reflex starts from, ends on, or is cancelled by (`game::moves`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Latch {
    /// The character's walk the server showed.
    Shown,
    /// A walk the server refused.
    Refused,
    /// The client's confirmation of a walk.
    ConfirmAsked,
    /// The map the server named.
    Named,
    /// The client's map information request.
    Asked,
    /// The map's information placing the character.
    Placed,
}

impl Latch {
    /// When `view` last heard it.
    fn heard(self, view: &View) -> Option<Heard> {
        match self {
            Self::Shown => view.moves.shown.map(|shown| shown.heard),
            Self::Refused => view.moves.refused.map(|refusal| refusal.heard),
            Self::ConfirmAsked => view.moves.confirm_asked,
            Self::Named => view.arrival.named.map(|named| named.heard),
            Self::Asked => view.arrival.asked,
            Self::Placed => view.arrival.placed,
        }
    }
}

/// How long the client may take: a fixed part, and a part per step of the walk shown, for a walk's confirmation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Window {
    pub fixed: Duration,
    pub per_step: Duration,
}

/// After the server says `after`, the client sends `echo` within `window`, unless one of `cancelled_by` comes first;
/// a reflex of no echo is a quiet the client needs, its window always waited out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Reflex {
    pub name: &'static str,
    pub after: Latch,
    pub echo: Option<Latch>,
    pub cancelled_by: &'static [Latch],
    pub window: Window,
    /// Where the window was measured.
    pub measure: &'static str,
}

const NONE: Duration = Duration::ZERO;

/// The client's reflexes the acts wait out.
pub(crate) const REFLEXES: &[Reflex] = &[
    Reflex {
        name: "the client's walk confirmation",
        after: Latch::Shown,
        echo: Some(Latch::ConfirmAsked),
        // A refused walk is not confirmed; a walk onto a map action's cell changes maps instead (`main` D73).
        cancelled_by: &[Latch::Refused, Latch::Named],
        window: Window {
            fixed: Duration::from_secs(1),
            per_step: Duration::from_millis(500),
        },
        measure: "`main` D69, 3.7.12.12: confirmed 0.38 to 2.9 s after the request, a step at most 186 ms running and \
                  491 ms walking",
    },
    Reflex {
        name: "the client's map information request",
        after: Latch::Named,
        echo: Some(Latch::Asked),
        cancelled_by: &[Latch::Placed],
        window: Window {
            fixed: Duration::from_millis(1_300),
            per_step: NONE,
        },
        measure: "`main` D73, 3.7.12.12: asked 0.6 to 1.3 s after the map named, 545 to 627 ms after a door",
    },
    Reflex {
        name: "the client drawing the map",
        after: Latch::Placed,
        echo: None,
        cancelled_by: &[],
        window: Window {
            fixed: Duration::from_millis(500),
            per_step: NONE,
        },
        measure: "`main` D77, 3.7.12.12: walks sent 1 and 50 ms after the map's information never confirmed, 100 ms \
                  and later confirmed; the journey's 533 to 549 ms after, every one confirmed",
    },
];

/// A reflex still pending: which, and until when at the latest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Busy {
    pub reflex: &'static str,
    pub until: Instant,
}

impl Reflex {
    /// Its window on `view`: per step of the walk shown, when it counts them.
    fn window(&self, view: &View) -> Duration {
        let steps = view.moves.shown.map_or(0, |shown| shown.steps);
        let steps = u32::try_from(steps).unwrap_or(u32::MAX);
        self.window.fixed + self.window.per_step.saturating_mul(steps)
    }

    /// Whether it is pending on `view` at `now`, and until when.
    fn pending(&self, view: &View, now: Instant) -> Option<Busy> {
        let after = self.after.heard(view)?;
        let until = after.at + self.window(view);
        let ended = |latch: Latch| latch.heard(view).is_some_and(|heard| heard.after(Some(after)));
        let answered = self.echo.is_some_and(ended) || self.cancelled_by.iter().copied().any(ended);
        (now < until && !answered).then_some(Busy {
            reflex: self.name,
            until,
        })
    }
}

/// Whether the client is done with what the server said on `view` at `now`: the first reflex pending otherwise. In a
/// fight, the map's reflexes no longer hold: the client confirms no walk and draws no map of the roleplay then.
pub(crate) fn calm(view: &View, now: Instant) -> Result<(), Busy> {
    if view.context == Some(Context::Fight) {
        return Ok(());
    }
    REFLEXES
        .iter()
        .find_map(|reflex| reflex.pending(view, now))
        .map_or(Ok(()), Err)
}

/// The rank of the last latch `view` heard, 0 for none: what came after an act's request is ranked above it.
pub(crate) fn last_rank(view: &View) -> u64 {
    let moves = view.moves;
    let arrival = view.arrival;
    [
        moves.shown.map(|shown| shown.heard),
        moves.refused.map(|refusal| refusal.heard),
        moves.confirmed,
        moves.confirm_asked,
        moves.client_moved,
        arrival.named.map(|named| named.heard),
        arrival.asked,
        arrival.placed,
    ]
    .into_iter()
    .flatten()
    .map(|heard| heard.n)
    .max()
    .unwrap_or(0)
}

#[cfg(test)]
mod tests;
