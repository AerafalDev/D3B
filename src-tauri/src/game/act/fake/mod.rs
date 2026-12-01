//! The fake game every workstream tests its acts and actions on (ADR 0028): a [`View`] on a fixed clock, and a script
//! saying how the game meets each request sent, in order: it answers (the view changes after a delay), refuses (the
//! view says so after a delay, as the server's refusal would) or stays silent. Changes the game makes alone (a fight
//! starting, the player walking) are scheduled with [`FakeGame::at`]. It never touches the relay: step 4's F10 adds a
//! fake game over the relay's streams, scripted alike, and neither counts as a measure in game.
//!
//! A game made by [`FakeGame::playing`] holds a real `game::Character` instead: its script gives the server's
//! messages ([`FakeGame::reply`], [`FakeGame::hear`]), which the character reads as the app does, and a scripted
//! client echoes them ([`client::Echoes`]): the walk's confirmation, the map's information request, each with the
//! server's answer (lessons, "The client's reflexes"). Its view is the character's, so the acts read the latches the
//! app builds.

pub(crate) mod client;

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use super::{Act, Outcome, Running, Step};
use crate::game::{Character, View};
use crate::protocol::{Message, Request};
use client::Echoes;

/// What the server says in answer to a request, read on the view when it is sent.
type Answer = Box<dyn FnOnce(&Request, &View) -> Vec<Message>>;

/// A change the game makes: of the view itself, or a message the character hears.
enum Change {
    View(Box<dyn FnOnce(&mut View)>),
    Hear(Message),
}

/// How the game meets a request the script matches.
enum Reply {
    /// The view changes `after` the request: an answer, or a refusal as the protocol would show it.
    After(Duration, Box<dyn FnOnce(&mut View)>),
    /// The server's messages, `after` the request, one after the other in one batch.
    Says(Duration, Answer),
    /// Nothing comes.
    Silence,
}

/// A line of the script: which request it meets, and how.
struct Rule {
    matches: Box<dyn Fn(&Request) -> bool>,
    reply: Reply,
}

/// The character played, when the game holds one, and its client.
struct Played {
    character: Character,
    echoes: Echoes,
    /// The cell each map's information places the character on, until [`FakeGame::lands_on`] says another.
    landing: i32,
}

/// The fake game: a view, a clock, a script, and what was sent.
pub(crate) struct FakeGame {
    view: View,
    played: Option<Played>,
    now: Instant,
    script: VecDeque<Rule>,
    due: Vec<(Instant, u64, Change)>,
    /// The order of the changes scheduled, which keeps a batch's order at one instant.
    scheduled: u64,
    sent: Vec<Request>,
}

impl FakeGame {
    /// A game showing `view`, its clock at `now`, with no script: every request meets silence.
    pub(crate) fn new(view: View, now: Instant) -> Self {
        Self {
            view,
            played: None,
            now,
            script: VecDeque::new(),
            due: Vec::new(),
            scheduled: 0,
            sent: Vec::new(),
        }
    }

    /// A game where the character `me` stands on `cell` of `map`, chosen and placed a second before `now`, so that
    /// the client is done drawing the map; its client echoes as `echoes` says.
    pub(crate) fn playing(me: i64, map: i64, cell: i32, echoes: Echoes, now: Instant) -> Self {
        let mut character = Character::default();
        let before = now.checked_sub(Duration::from_secs(1)).unwrap_or(now);
        for message in [client::chosen(me), client::named(map), client::placed(map, me, cell)] {
            character.apply(&message, before, 0);
        }
        let view = character.view(now, 0);
        let mut game = Self::new(view, now);
        game.played = Some(Played {
            character,
            echoes,
            landing: cell,
        });
        game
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

    /// The next request `matches` takes is answered by the server's messages `answer` gives, read on the request and
    /// the view when it was sent, `after` it.
    pub(crate) fn reply(
        &mut self,
        matches: impl Fn(&Request) -> bool + 'static,
        after: Duration,
        answer: impl FnOnce(&Request, &View) -> Vec<Message> + 'static,
    ) -> &mut Self {
        self.script.push_back(Rule {
            matches: Box::new(matches),
            reply: Reply::Says(after, Box::new(answer)),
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
        self.schedule(after, Change::View(Box::new(change)));
        self
    }

    /// The character hears `message` `after` now, whatever is sent: the server's own, or the client's.
    pub(crate) fn hear(&mut self, after: Duration, message: Message) -> &mut Self {
        self.schedule(after, Change::Hear(message));
        self
    }

    /// The client echoes as `echoes` says from now on.
    pub(crate) fn echoes(&mut self, echoes: Echoes) -> &mut Self {
        self.played_mut().echoes = echoes;
        self
    }

    /// Each map's information places the character on `cell` from now on, until another is said.
    pub(crate) fn lands_on(&mut self, cell: i32) -> &mut Self {
        self.played_mut().landing = cell;
        self
    }

    fn schedule(&mut self, after: Duration, change: Change) {
        self.scheduled += 1;
        self.due.push((self.now + after, self.scheduled, change));
    }

    fn played_mut(&mut self) -> &mut Played {
        self.played
            .as_mut()
            .unwrap_or_else(|| panic!("a game of messages is made by FakeGame::playing"))
    }

    /// Sends `request`: the first line of the script that matches it is taken; none is silence.
    pub(crate) fn send(&mut self, request: Request) {
        let index = self.script.iter().position(|rule| (rule.matches)(&request));
        match index.and_then(|index| self.script.remove(index)).map(|rule| rule.reply) {
            Some(Reply::After(after, change)) => self.schedule(after, Change::View(change)),
            Some(Reply::Says(after, answer)) => {
                for message in answer(&request, &self.view) {
                    self.schedule(after, Change::Hear(message));
                }
            }
            Some(Reply::Silence) | None => {}
        }
        self.sent.push(request);
    }

    /// Moves the clock on by `by`, the changes due by then made in their order, and the client's echoes of what the
    /// character hears scheduled in turn.
    pub(crate) fn advance(&mut self, by: Duration) {
        self.now += by;
        loop {
            let now = self.now;
            let next = self
                .due
                .iter()
                .enumerate()
                .filter(|(_, (at, _, _))| *at <= now)
                .min_by_key(|(_, (at, order, _))| (*at, *order))
                .map(|(index, _)| index);
            let Some(index) = next else { break };
            let (at, _, change) = self.due.remove(index);
            self.make(change, at);
        }
        if let Some(played) = &self.played {
            self.view = played.character.view(self.now, 0);
        }
    }

    /// Makes `change`, due at `at`.
    fn make(&mut self, change: Change, at: Instant) {
        match change {
            Change::View(change) => {
                assert!(self.played.is_none(), "a game of messages changes by messages");
                change(&mut self.view);
            }
            Change::Hear(message) => {
                let played = self.played_mut();
                played.character.apply(&message, at, 0);
                let (echoes, landing) = (played.echoes, played.landing);
                let view = played.character.view(at, 0);
                for (after, echo) in client::echoes(echoes, &message, &view, landing) {
                    self.scheduled += 1;
                    self.due.push((at + after, self.scheduled, Change::Hear(echo)));
                }
                self.view = view;
            }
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

#[cfg(test)]
mod tests;
