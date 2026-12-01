//! A character's actor (`docs/play.md`, step 4's R1): the one run of a character, driven by the player's Play, Pause
//! and Stop and by the views the game sends, on a clock it is given. It holds ADR 0022's watchdog: running, a run that
//! sends nothing to the game for [`WATCHDOG`] blocks. Away (no view) or in a fight the run does nothing and has no
//! watchdog; the node at work starts over once the character is back or the fight ended (the player fights by hand
//! until step 6). [`task`] runs it as a Tokio task; the actor itself is plain, so tests drive it by hand.

mod actors;
mod task;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use serde_json::Value;

pub(crate) use actors::{Actors, Noticed, Remembered, Told};
pub(crate) use task::spawn;

use super::{Blocked, Knows, Notice, Run, State};
use crate::game::{Context, View};

/// How long a running run may send nothing to the game (ADR 0022): well before the server's idle kick at about 30
/// minutes (the C# version's D464).
pub(crate) const WATCHDOG: Duration = Duration::from_mins(10);

/// What the player asks of a character's run.
pub(crate) enum Command {
    /// Resumes a paused run, or starts this one, its blueprint compiled with the character's settings and memory, when
    /// none is under way: a run under way or paused keeps its copy until Stop (the owner, 2026-11-30). With none given
    /// it only resumes, so that a blueprint changed since is not read for a run that keeps its copy.
    Play(Option<Box<Run>>),
    Pause,
    /// Ends the run where it is; the next Play starts from On start.
    Stop,
}

/// Where a character's run stands, as the interface says it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Status {
    /// No run: never played, or stopped.
    Stopped,
    Running {
        waiting: Option<Waiting>,
    },
    Paused,
    Finished,
    Blocked(Blocked),
}

/// What a running run does now (B9, the owner, 2026-12-01): the node at work, since when, and until when at the latest
/// it waits, which the status line says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Doing {
    pub(crate) blueprint: String,
    pub(crate) graph: String,
    pub(crate) node: String,
    /// When the flow reached it.
    pub(crate) since: Instant,
    /// The latest moment it waits until, when it waits on the clock.
    pub(crate) until: Option<Instant>,
}

/// What an actor tells of its run at each change (B9): where it stands, what it does when it runs, and the blueprint it
/// keeps its copy of, none without a run.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Report {
    pub(crate) status: Status,
    pub(crate) doing: Option<Doing>,
    pub(crate) blueprint: Option<String>,
}

/// Why a running run does nothing for now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Waiting {
    /// The character is not connected, or not chosen yet.
    Away,
    /// It fights, by hand until step 6.
    Fight,
}

/// A character's run and what its actor knows of the game.
#[derive(Default)]
pub(crate) struct Actor {
    run: Option<Run>,
    view: Option<View>,
    /// Since when the run, running and here, sent nothing: the watchdog's start.
    quiet_since: Option<Instant>,
    /// The graph and node last at work with the run's count of entries, and since when.
    at_work: Option<((String, String, u64), Instant)>,
}

impl Actor {
    /// What the player asked, at `now`.
    pub(crate) fn command(&mut self, command: Command, knows: &dyn Knows, now: Instant) {
        match command {
            Command::Play(fresh) => match self.run.as_ref().map(Run::state) {
                Some(State::Paused) => {
                    if let Some(run) = &mut self.run {
                        run.resume();
                    }
                }
                Some(State::Ready | State::Running) => {}
                Some(State::Finished | State::Blocked(_)) | None => {
                    if let Some(fresh) = fresh {
                        self.run = Some(*fresh);
                        self.quiet_since = None;
                        self.at_work = None;
                    }
                }
            },
            Command::Pause => {
                if let Some(run) = &mut self.run {
                    run.pause();
                }
                // The node at work starts over at Play: its time too.
                self.at_work = None;
            }
            Command::Stop => {
                self.run = None;
                self.at_work = None;
            }
        }
        self.advance(knows, now);
    }

    /// The game's view of the character changed; `None` once its connection closed. A view with no character chosen
    /// yet is away too.
    pub(crate) fn seen(&mut self, view: Option<View>, knows: &dyn Knows, now: Instant) {
        self.view = view;
        self.advance(knows, now);
    }

    /// The clock reached [`Actor::wake`].
    pub(crate) fn tick(&mut self, knows: &dyn Knows, now: Instant) {
        self.advance(knows, now);
    }

    /// The run sent a request to the game at `now`: the watchdog counts again from it.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the acts send from step 4's R3, the first walk")
    )]
    pub(crate) fn sent(&mut self, now: Instant) {
        if self.quiet_since.is_some() {
            self.quiet_since = Some(now);
        }
    }

    /// Where the run stands, what it does and its blueprint, as told at each change.
    pub(crate) fn report(&self) -> Report {
        Report {
            status: self.status(),
            doing: self.doing(),
            blueprint: self.run.as_ref().map(|run| run.blueprint().to_owned()),
        }
    }

    /// What the blueprint's Notify nodes told since this was last asked, oldest first.
    pub(crate) fn notices(&mut self) -> Vec<Notice> {
        self.run.as_mut().map(Run::notices).unwrap_or_default()
    }

    /// The memory of the run's blueprint, when it changed since this was last asked: its blueprint's id and its values.
    pub(crate) fn remembered(&mut self) -> Option<(String, BTreeMap<String, Value>)> {
        let run = self.run.as_mut()?;
        let (memory, changed) = run.memory();
        // A run built without a blueprint (a test's program) has no memory of its own to keep.
        (changed && !run.blueprint().is_empty()).then(|| (run.blueprint().to_owned(), memory))
    }

    /// The latest moment to tick again: the node at work's, or the watchdog's.
    pub(crate) fn wake(&self) -> Option<Instant> {
        let run = self.run.as_ref()?.wake();
        let watchdog = self.quiet_since.map(|since| since + WATCHDOG);
        run.into_iter().chain(watchdog).min()
    }

    /// What the run does now, when it runs here: none stopped, paused, ended, away or fighting.
    pub(crate) fn doing(&self) -> Option<Doing> {
        let run = self.run.as_ref()?;
        if self.status() != (Status::Running { waiting: None }) {
            return None;
        }
        let ((graph, node, _), since) = self.at_work.clone()?;
        Some(Doing {
            blueprint: run.blueprint().to_owned(),
            graph,
            node,
            since,
            until: run.ends(),
        })
    }

    pub(crate) fn status(&self) -> Status {
        let Some(run) = &self.run else {
            return Status::Stopped;
        };
        match run.state() {
            State::Ready | State::Running => Status::Running {
                waiting: match self.here() {
                    None => Some(Waiting::Away),
                    Some(view) if fighting(view) => Some(Waiting::Fight),
                    Some(_) => None,
                },
            },
            State::Paused => Status::Paused,
            State::Finished => Status::Finished,
            State::Blocked(blocked) => Status::Blocked(blocked.clone()),
        }
    }

    fn advance(&mut self, knows: &dyn Knows, now: Instant) {
        let Some(run) = &mut self.run else {
            self.quiet_since = None;
            return;
        };
        if !matches!(run.state(), State::Ready | State::Running) {
            self.quiet_since = None;
            return;
        }
        let view = self.view.as_ref().filter(|view| view.who.is_some());
        match view {
            // Away or fighting, the run does nothing and its node at work starts over after: as when away.
            None => {
                run.advance(None, knows, now);
                self.quiet_since = None;
                self.at_work = None;
                return;
            }
            Some(view) if fighting(view) => {
                run.advance(None, knows, now);
                self.quiet_since = None;
                self.at_work = None;
                return;
            }
            Some(view) => {
                let since = *self.quiet_since.get_or_insert(now);
                if now.saturating_duration_since(since) >= WATCHDOG {
                    run.nothing_sent();
                } else {
                    run.advance(Some(view), knows, now);
                }
                if !matches!(run.state(), State::Ready | State::Running) {
                    self.quiet_since = None;
                }
            }
        }
        // The node at work, and since when: the flow entering a node, another or the same again, starts its time again.
        let at = run.at_work();
        if self.at_work.as_ref().is_none_or(|(before, _)| *before != at) {
            self.at_work = Some((at, now));
        }
    }
}

impl Actor {
    /// The view of a character chosen: before, at the selection, it is away.
    fn here(&self) -> Option<&View> {
        self.view.as_ref().filter(|view| view.who.is_some())
    }
}

fn fighting(view: &View) -> bool {
    view.context == Some(Context::Fight)
}
