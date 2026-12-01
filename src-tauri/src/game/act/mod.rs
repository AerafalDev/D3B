//! The acts (ADR 0021, ADR 0028): what the game layer does in the game, each a state machine started on a view and
//! polled on a given clock, ending done, refused with its typed reason, with no answer past its deadline, or
//! interrupted. The contract is a trait, so that each workstream adds its acts in its own folder: the game's map, NPC
//! and storage acts here, the fights' with the fight domain (the owner, 2026-11-30).
//!
//! An act reads only the [`View`]: the server's answers and refusals reach it as the state the protocol builds. Its
//! deadline comes from its family's table, each value citing its measure; [`Running`] turns a wait past it into
//! [`Outcome::NoAnswer`], so no act checks its own clock. [`Running`] also polls no act, nor starts one, until the
//! client is done with what the server said ([`reflexes::calm`]), so no act races the client. The runtime holds acts erased ([`AnyAct`]), their refusals
//! keeping their type and their words ([`Refused`]).
#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the game's acts come with step 4's F10, the runtime drives them from R1"
    )
)]

pub(crate) mod change_map;

#[cfg(test)]
pub(crate) mod fake;

pub(crate) mod reflexes;

pub(crate) mod walk;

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

/// The longest an act not started yet waits on the client: its own deadline is its requests', and a reflex's window
/// may be longer, the longest walk, about 56 steps of at most 204 ms run, confirmed within 18.2 s (`reflexes`). Past it, the client kept busy without end
/// (the player walking on and on) ends the act with no answer (settled alone, ADR 0022).
const MOST_GATED: Duration = Duration::from_secs(30);

/// An act under way: the last time it sent (or was made, before it sent), against which its deadline counts, how many
/// requests it sent, whether it started, and the client's reflex it waits on.
#[derive(Debug)]
pub(crate) struct Running<A> {
    act: A,
    since: Instant,
    sent: u32,
    started: bool,
    /// The rank of the last latch heard when it last sent (or was made): the player's move ranked above it is since.
    mark: u64,
    /// The client's reflex the act waits on, while it waits.
    gated: Option<&'static str>,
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
    /// Starts `act` on `view` at `now`: its first request if it sends one, or its refusal. While the client is busy
    /// ([`reflexes::calm`]), it is not started yet: it starts at the first poll that finds the client calm, its
    /// refusal then ending that poll.
    pub(crate) fn start(act: A, view: &View, now: Instant) -> Result<(Self, Option<Request>), A::Refusal> {
        let mut running = Self {
            act,
            since: now,
            sent: 0,
            started: false,
            mark: reflexes::last_rank(view),
            gated: None,
        };
        if running.wait(view, now) {
            return Ok((running, None));
        }
        running.started = true;
        let request = running.act.start(view, now)?;
        running.sent = u32::from(request.is_some());
        Ok((running, request))
    }

    /// Polls the act on `view` at `now`: past its deadline with nothing ended, or past its most requests, no answer.
    ///
    /// While the client is busy, the act is not polled at all: it neither moves on nor gives a request the view has
    /// made stale, and once the client is calm it reads the view as it is then, a fight or the player's hand
    /// included; the player's own move since its last request ends the wait at once. Once started, the wait counts
    /// against its deadline (before, against [`MOST_GATED`]), from its last request (or its making), so a client kept busy
    /// without end (the player walking every second) ends it with no answer, naming the client's reflex.
    pub(crate) fn poll(&mut self, view: &View, now: Instant) -> Step<A::Refusal> {
        let waited = now.saturating_duration_since(self.since);
        if self.wait(view, now) {
            let player = view.moves.client_moved.is_some_and(|moved| moved.n > self.mark);
            return match self.gated {
                _ if player => Step::Ended(Outcome::Interrupted(Interruption::Player)),
                Some(reflex) if waited > self.gate_deadline() => Step::Ended(Outcome::NoAnswer {
                    awaited: reflex,
                    waited,
                }),
                _ => Step::Pending,
            };
        }
        if !self.started {
            self.started = true;
            match self.act.start(view, now) {
                Err(refusal) => return Step::Ended(Outcome::Refused(refusal)),
                Ok(Some(request)) => return self.send(request, view, now),
                Ok(None) => self.since = now,
            }
        }
        match self.act.poll(view, now) {
            Poll::Ended(outcome) => Step::Ended(outcome),
            Poll::Send(_) if self.sent >= MOST_REQUESTS => Step::Ended(Outcome::NoAnswer {
                awaited: self.act.awaits(),
                waited,
            }),
            Poll::Send(request) => self.send(request, view, now),
            Poll::Pending if waited > self.act.deadline().longest => Step::Ended(Outcome::NoAnswer {
                awaited: self.act.awaits(),
                waited,
            }),
            Poll::Pending => Step::Pending,
        }
    }

    /// How long it may wait on the client: its deadline once it started, else [`MOST_GATED`].
    fn gate_deadline(&self) -> Duration {
        if self.started {
            self.act.deadline().longest
        } else {
            MOST_GATED
        }
    }

    /// Whether the client is busy on `view` at `now`, noting its reflex.
    fn wait(&mut self, view: &View, now: Instant) -> bool {
        self.gated = reflexes::calm(view, now).err().map(|busy| busy.reflex);
        self.gated.is_some()
    }

    /// Sends `request` on `view` at `now`: its deadline starts from it.
    fn send(&mut self, request: Request, view: &View, now: Instant) -> Step<A::Refusal> {
        self.since = now;
        self.mark = reflexes::last_rank(view);
        self.sent += 1;
        Step::Send(request)
    }

    /// What it waits for: the client's reflex while the gate holds it, else its act's.
    fn awaiting(&self) -> &'static str {
        self.gated.unwrap_or_else(|| self.act.awaits())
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
        self.awaiting()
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
