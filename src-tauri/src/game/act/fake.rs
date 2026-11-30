//! The fake game every workstream tests its acts and actions on (ADR 0028): a [`View`] on a fixed clock, and a script
//! saying how the game meets each request sent, in order: it answers (the view changes after a delay), refuses (the
//! view says so after a delay, as the server's refusal would) or stays silent. Changes the game makes alone (a fight
//! starting, the player walking) are scheduled with [`FakeGame::at`]. It never touches the relay: step 4's F10 adds a
//! fake game over the relay's streams, scripted alike, and neither counts as a measure in game.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use super::{Act, Outcome, Running, Step};
use crate::game::View;
use crate::protocol::Request;

/// A change of the view the game makes.
type Change = Box<dyn FnOnce(&mut View)>;

/// How the game meets a request the script matches.
enum Reply {
    /// The view changes `after` the request: an answer, or a refusal as the protocol would show it.
    After(Duration, Change),
    /// Nothing comes.
    Silence,
}

/// A line of the script: which request it meets, and how.
struct Rule {
    matches: Box<dyn Fn(&Request) -> bool>,
    reply: Reply,
}

/// The fake game: a view, a clock, a script, and what was sent.
pub(crate) struct FakeGame {
    view: View,
    now: Instant,
    script: VecDeque<Rule>,
    due: Vec<(Instant, Change)>,
    sent: Vec<Request>,
}

impl FakeGame {
    /// A game showing `view`, its clock at `now`, with no script: every request meets silence.
    pub(crate) fn new(view: View, now: Instant) -> Self {
        Self {
            view,
            now,
            script: VecDeque::new(),
            due: Vec::new(),
            sent: Vec::new(),
        }
    }

    /// The next request `matches` takes is answered: `change` comes `after` it.
    pub(crate) fn answer(
        &mut self,
        matches: impl Fn(&Request) -> bool + 'static,
        after: Duration,
        change: impl FnOnce(&mut View) + 'static,
    ) -> &mut Self {
        self.script.push_back(Rule {
            matches: Box::new(matches),
            reply: Reply::After(after, Box::new(change)),
        });
        self
    }

    /// The next request `matches` takes meets silence, the script going on with the next.
    pub(crate) fn silence(&mut self, matches: impl Fn(&Request) -> bool + 'static) -> &mut Self {
        self.script.push_back(Rule {
            matches: Box::new(matches),
            reply: Reply::Silence,
        });
        self
    }

    /// `change` comes `after` now, whatever is sent: a fight starting, the player walking, the connection closing.
    pub(crate) fn at(&mut self, after: Duration, change: impl FnOnce(&mut View) + 'static) -> &mut Self {
        self.due.push((self.now + after, Box::new(change)));
        self
    }

    /// Sends `request`: the first line of the script that matches it is taken; none is silence.
    pub(crate) fn send(&mut self, request: Request) {
        let index = self.script.iter().position(|rule| (rule.matches)(&request));
        if let Some(Rule {
            reply: Reply::After(after, change),
            ..
        }) = index.and_then(|index| self.script.remove(index))
        {
            self.due.push((self.now + after, change));
        }
        self.sent.push(request);
    }

    /// Moves the clock on by `by`, the changes due by then made in their order.
    pub(crate) fn advance(&mut self, by: Duration) {
        self.now += by;
        let now = self.now;
        let mut due: Vec<_> = std::mem::take(&mut self.due);
        due.sort_by_key(|(at, _)| *at);
        let (ready, later): (Vec<_>, Vec<_>) = due.into_iter().partition(|(at, _)| *at <= now);
        self.due = later;
        for (_, change) in ready {
            change(&mut self.view);
        }
    }

    /// Runs `act` to its end, polled every `tick`: its refusal before sending, or its outcome. A tick of zero would
    /// never reach a deadline, a bug of the test that calls it.
    pub(crate) fn run<A: Act>(&mut self, act: A, tick: Duration) -> Outcome<A::Refusal> {
        assert!(!tick.is_zero(), "the fake game's clock moves on at each poll");
        let (mut running, request) = match Running::start(act, &self.view, self.now) {
            Ok(started) => started,
            Err(refusal) => return Outcome::Refused(refusal),
        };
        if let Some(request) = request {
            self.send(request);
        }
        loop {
            self.advance(tick);
            match running.poll(&self.view, self.now) {
                Step::Send(request) => self.send(request),
                Step::Pending => {}
                Step::Ended(outcome) => return outcome,
            }
        }
    }

    pub(crate) fn view(&self) -> &View {
        &self.view
    }

    pub(crate) fn now(&self) -> Instant {
        self.now
    }

    /// Every request sent, in order.
    pub(crate) fn sent(&self) -> &[Request] {
        &self.sent
    }
}
