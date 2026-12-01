//! The client's reflexes and the calm gate (lessons, "The client's reflexes"): the official client is an actor of its
//! own, which answers what the server says within a measured window: it confirms a walk once arrived, asks what is on
//! a new map, draws it. A request the bot sends inside such a window races the client, which then closes or does not
//! follow what the bot started (`main` D77, D81, D85). So no act sends while a reflex is pending: [`calm`] says whether
//! the view is calm, and [`super::Running`] holds an act's requests until it is, every act alike.
//!
//! Each reflex is data, its window citing its measure; the capture replay counts its echoes inside the window.

use std::time::{Duration, Instant};

use crate::game::path::timing::wait_for;
use crate::game::{Context, Heard, View};

/// A latch of the view a reflex starts from, ends on, or is cancelled by (`game::latch::moves`).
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

/// How long the client may take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Window {
    Fixed(Duration),
    /// As long as a walk shown takes to arrive, with its margin (`game::path::timing`).
    WalkShown,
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

/// The client's reflexes the acts wait out.
pub(crate) const REFLEXES: &[Reflex] = &[
    Reflex {
        name: "the client's walk confirmation",
        after: Latch::Shown,
        echo: Some(Latch::ConfirmAsked),
        // A refused walk is not confirmed; a walk onto a map action's cell changes maps instead (`main` D73).
        cancelled_by: &[Latch::Refused, Latch::Named],
        window: Window::WalkShown,
        measure: "the walk's predicted duration, one and a half times it and a second (`game::path::timing`): on the \
                  owner's captures of 3.7.14.18, confirmed at most 1.18 times the prediction at the 99th centile",
    },
    Reflex {
        name: "the client's map information request",
        after: Latch::Named,
        echo: Some(Latch::Asked),
        cancelled_by: &[Latch::Placed],
        window: Window::Fixed(Duration::from_millis(1_300)),
        measure: "`main` D73, 3.7.12.12: asked 0.6 to 1.3 s after the map named, 545 to 627 ms after a door",
    },
    Reflex {
        name: "the client drawing the map",
        after: Latch::Placed,
        echo: None,
        cancelled_by: &[],
        window: Window::Fixed(Duration::from_millis(500)),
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
    /// Its window on `view`.
    pub(crate) fn window(&self, view: &View) -> Duration {
        match self.window {
            Window::Fixed(window) => window,
            Window::WalkShown => wait_for(view.moves.shown.map_or(Duration::ZERO, |shown| shown.walked)),
        }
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
        view.uses.used.map(|used| used.heard),
        view.uses.refused.map(|refused| refused.heard),
        view.uses.ended,
        view.dialogs.opened.map(|opened| opened.heard),
        view.dialogs.question.as_ref().map(|question| question.heard),
        view.dialogs.refused,
        view.dialogs.left.map(|left| left.heard),
        view.dialogs.exchange.map(|exchange| exchange.heard),
        view.dialogs.exchange_left.map(|left| left.heard),
        view.text.as_ref().map(|text| text.heard),
    ]
    .into_iter()
    .flatten()
    .map(|heard| heard.n)
    .max()
    .unwrap_or(0)
}

#[cfg(test)]
mod tests;
