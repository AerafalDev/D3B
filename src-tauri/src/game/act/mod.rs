//! The acts (ADR 0021, ADR 0028): what the game layer does in the game, each a state machine started on a view and
//! polled on a given clock, ending done, refused with its typed reason, with no answer past its deadline, or
//! interrupted. The contract is a trait, so that each workstream adds its acts in its own folder: the game's map, NPC
//! and storage acts here, the fights' with the fight domain (the owner, 2026-11-30).
//!
//! An act reads only the [`View`]: the server's answers and refusals reach it as the state the protocol builds. Its
//! deadline comes from its family's table, each value citing its measure; [`Running`] turns a wait past it into
//! [`Outcome::NoAnswer`], so no act checks its own clock. The runtime holds acts erased ([`AnyAct`]), their refusals
//! keeping their type and their words ([`Refused`]).
#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the game's acts come with step 4's F10, the runtime drives them from R1"
    )
)]

#[cfg(test)]
pub(crate) mod fake;

use std::any::Any;
use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::View;
use crate::protocol::Request;

/// The longest an act waits for the game, and the measure it comes from (ADR 0022: every wait has a deadline).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Deadline {
    pub(crate) longest: Duration,
    /// Where the value was measured: a decision of the C# version, a study or a capture, with its build.
    pub(crate) measure: &'static str,
}

/// What took the game away from an act before it ended (ADR 0022).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Interruption {
    /// A fight started.
    Fight,
    /// The player acted through the client: a walk, a map change, a use, a talk or a reply of their own.
    #[cfg_attr(test, expect(dead_code, reason = "the game's acts say it from step 4's F10"))]
    Player,
    /// The connection closed.
    #[cfg_attr(test, expect(dead_code, reason = "the game's acts say it from step 4's F10"))]
    Closed,
}

/// How an act ended, its refusal of type `R`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Outcome<R> {
    Done,
    /// The server, or the view before anything was sent, refused it: why, typed per act.
    Refused(R),
    /// Nothing came within its deadline: what it waited for, and how long.
    NoAnswer {
        awaited: &'static str,
        waited: Duration,
    },
    Interrupted(Interruption),
}

/// Where an act stands.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Poll<R> {
    /// It waits on the game.
    Pending,
    /// It sends another request, a step of its own (a walk to the edge, then the map change), and waits again; its
    /// deadline starts again from it.
    Send(Request),
    Ended(Outcome<R>),
}

/// An act of the game layer.
pub(crate) trait Act {
    /// Why the server refuses it, typed per act (ADR 0021): the outcomes an action turns into Failed with its reason.
    type Refusal: Clone + fmt::Debug + fmt::Display + Send + Sync + 'static;

    /// Its name in the logs and the run's line: `walk`, `change_map`.
    fn name(&self) -> &'static str;

    /// What it waits for, said when nothing comes: "the walk's arrival".
    fn awaits(&self) -> &'static str;

    /// Its deadline, from its family's table.
    fn deadline(&self) -> Deadline;

    /// The request that starts it, read on `view` at `now`: none when there is nothing to send (already there), the
    /// first poll then saying it is done; refused before anything is sent when the view says it cannot be done.
    fn start(&mut self, view: &View, now: Instant) -> Result<Option<Request>, Self::Refusal>;

    /// Where it stands on `view` at `now`. It never says [`Outcome::NoAnswer`]: [`Running`] does, from its deadline.
    fn poll(&mut self, view: &View, now: Instant) -> Poll<Self::Refusal>;
}

/// The most requests one act sends: a walk's legs and a map change are a few, so more is an act re-sending without
/// end, which would wait for ever since its deadline starts again at each request (settled alone, ADR 0022).
const MOST_REQUESTS: u32 = 32;

/// An act under way: the last time it sent, against which its deadline counts, and how many requests it sent.
#[derive(Debug)]
pub(crate) struct Running<A> {
    act: A,
    since: Instant,
    sent: u32,
}

/// What a running act asks of its caller.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Step<R> {
    /// Send this request to the game, then poll again.
    Send(Request),
    Pending,
    Ended(Outcome<R>),
}

impl<A: Act> Running<A> {
    /// Starts `act` on `view` at `now`: its first request if it sends one, or its refusal.
    pub(crate) fn start(mut act: A, view: &View, now: Instant) -> Result<(Self, Option<Request>), A::Refusal> {
        let request = act.start(view, now)?;
        let sent = u32::from(request.is_some());
        Ok((Self { act, since: now, sent }, request))
    }

    /// Polls the act on `view` at `now`: past its deadline with nothing ended, or past its most requests, no answer.
    pub(crate) fn poll(&mut self, view: &View, now: Instant) -> Step<A::Refusal> {
        match self.act.poll(view, now) {
            Poll::Ended(outcome) => Step::Ended(outcome),
            Poll::Send(_) if self.sent >= MOST_REQUESTS => Step::Ended(Outcome::NoAnswer {
                awaited: self.act.awaits(),
                waited: now.saturating_duration_since(self.since),
            }),
            Poll::Send(request) => {
                self.since = now;
                self.sent += 1;
                Step::Send(request)
            }
            Poll::Pending => {
                let waited = now.saturating_duration_since(self.since);
                if waited > self.act.deadline().longest {
                    Step::Ended(Outcome::NoAnswer {
                        awaited: self.act.awaits(),
                        waited,
                    })
                } else {
                    Step::Pending
                }
            }
        }
    }
}

/// A refusal of any act: its act's name, its words, and its typed reason, which [`Refused::reason`] reads back.
#[derive(Debug, Clone)]
pub(crate) struct Refused {
    pub(crate) act: &'static str,
    pub(crate) text: String,
    typed: Arc<dyn Any + Send + Sync>,
}

impl Refused {
    /// The refusal as its act typed it, when it is of type `R`.
    pub(crate) fn reason<R: 'static>(&self) -> Option<&R> {
        self.typed.downcast_ref()
    }
}

impl PartialEq for Refused {
    fn eq(&self, other: &Self) -> bool {
        self.act == other.act && self.text == other.text
    }
}

/// An act whose refusals are erased into [`Refused`], as the runtime holds every act alike.
pub(crate) trait AnyAct {
    fn name(&self) -> &'static str;
    fn awaits(&self) -> &'static str;
    fn poll(&mut self, view: &View, now: Instant) -> Step<Refused>;
}

impl<A: Act> AnyAct for Running<A> {
    fn name(&self) -> &'static str {
        self.act.name()
    }

    fn awaits(&self) -> &'static str {
        self.act.awaits()
    }

    fn poll(&mut self, view: &View, now: Instant) -> Step<Refused> {
        let name = self.act.name();
        match Running::poll(self, view, now) {
            Step::Send(request) => Step::Send(request),
            Step::Pending => Step::Pending,
            Step::Ended(outcome) => Step::Ended(match outcome {
                Outcome::Done => Outcome::Done,
                Outcome::Refused(reason) => Outcome::Refused(Refused {
                    act: name,
                    text: reason.to_string(),
                    typed: Arc::new(reason),
                }),
                Outcome::NoAnswer { awaited, waited } => Outcome::NoAnswer { awaited, waited },
                Outcome::Interrupted(why) => Outcome::Interrupted(why),
            }),
        }
    }
}

#[cfg(test)]
mod tests;
