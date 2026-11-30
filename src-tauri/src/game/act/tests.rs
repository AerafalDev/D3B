//! The contract on a test act walking to a cell, on the fake game's fixed clock: each outcome, the deadline counted
//! from the last request, and a refusal erased keeping its type.

use std::fmt;
use std::time::{Duration, Instant};

use super::fake::FakeGame;
use super::{Act, AnyAct, Deadline, Interruption, Outcome, Poll, Running, Step};
use crate::game::{Context, View};
use crate::protocol::Request;
use crate::protocol::game::MapMovementRequest;

const MAP: i64 = 191_106_048;
const SECOND: Duration = Duration::from_secs(1);
/// The cell a refused walk puts the character back on, as the server does (D85, corrected by the captures).
const HELD: i32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
enum WalkRefused {
    /// No map to walk on.
    NoMap,
    /// The server put the character back.
    Held,
}

impl fmt::Display for WalkRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoMap => "no map",
            Self::Held => "held",
        })
    }
}

/// Walks to `to`, in `legs` requests: each leg's arrival sends the next.
struct Walk {
    to: i32,
    legs: u8,
}

fn walk_to(cell: i32) -> Request {
    Request::MapMovementRequest(MapMovementRequest {
        key_movements: vec![cell],
        map_id: MAP,
        flag_3: false,
    })
}

fn is_walk(request: &Request) -> bool {
    matches!(request, Request::MapMovementRequest(_))
}

impl Act for Walk {
    type Refusal = WalkRefused;

    fn name(&self) -> &'static str {
        "walk"
    }

    fn awaits(&self) -> &'static str {
        "the walk's arrival"
    }

    fn deadline(&self) -> Deadline {
        Deadline {
            longest: 5 * SECOND,
            measure: "the tests' own",
        }
    }

    fn start(&mut self, view: &View, _: Instant) -> Result<Option<Request>, WalkRefused> {
        view.map_id.ok_or(WalkRefused::NoMap)?;
        Ok((view.cell != Some(self.to)).then(|| walk_to(self.to)))
    }

    fn poll(&mut self, view: &View, _: Instant) -> Poll<WalkRefused> {
        if view.context == Some(Context::Fight) {
            return Poll::Ended(Outcome::Interrupted(Interruption::Fight));
        }
        match view.cell {
            Some(HELD) => Poll::Ended(Outcome::Refused(WalkRefused::Held)),
            Some(cell) if cell == self.to && self.legs > 1 => {
                self.legs -= 1;
                self.to += 1;
                Poll::Send(walk_to(self.to))
            }
            Some(cell) if cell == self.to => Poll::Ended(Outcome::Done),
            _ => Poll::Pending,
        }
    }
}

fn on_map() -> View {
    View {
        map_id: Some(MAP),
        cell: Some(300),
        ..View::default()
    }
}

fn game() -> FakeGame {
    FakeGame::new(on_map(), Instant::now())
}

#[test]
fn an_answered_walk_is_done_and_its_request_sent() {
    let mut game = game();
    game.answer(is_walk, 2 * SECOND, |view| view.cell = Some(310));
    assert_eq!(game.run(Walk { to: 310, legs: 1 }, SECOND), Outcome::Done);
    assert_eq!(game.sent(), [walk_to(310)]);
    assert_eq!(game.view().cell, Some(310));
}

#[test]
fn a_refusal_is_typed_before_sending_and_from_the_server() {
    let mut game = FakeGame::new(View::default(), Instant::now());
    assert_eq!(
        game.run(Walk { to: 310, legs: 1 }, SECOND),
        Outcome::Refused(WalkRefused::NoMap)
    );
    assert_eq!(game.sent(), [], "nothing sent");
    let mut game = self::game();
    game.answer(is_walk, SECOND, |view| view.cell = Some(HELD));
    assert_eq!(
        game.run(Walk { to: 310, legs: 1 }, SECOND),
        Outcome::Refused(WalkRefused::Held)
    );
}

#[test]
fn silence_ends_in_no_answer_past_the_deadline_never_before() {
    let mut game = game();
    game.silence(is_walk);
    let started = game.now();
    let outcome = game.run(Walk { to: 310, legs: 1 }, SECOND);
    assert_eq!(
        outcome,
        Outcome::NoAnswer {
            awaited: "the walk's arrival",
            waited: 6 * SECOND
        }
    );
    assert_eq!(
        game.now().duration_since(started),
        6 * SECOND,
        "the first poll past 5 s"
    );
}

#[test]
fn the_deadline_counts_from_the_last_request() {
    let mut game = game();
    game.answer(is_walk, 4 * SECOND, |view| view.cell = Some(310));
    game.answer(is_walk, 4 * SECOND, |view| view.cell = Some(311));
    assert_eq!(
        game.run(Walk { to: 310, legs: 2 }, SECOND),
        Outcome::Done,
        "8 s in all, 4 s each"
    );
    assert_eq!(game.sent(), [walk_to(310), walk_to(311)]);
}

#[test]
fn an_act_with_nothing_to_send_sends_nothing_and_is_done() {
    let mut game = game();
    assert_eq!(game.run(Walk { to: 300, legs: 1 }, SECOND), Outcome::Done);
    assert_eq!(game.sent(), [], "already there");
}

/// Re-sends its walk at each poll, as an act would that never meets what it waits for.
struct Again;

impl Act for Again {
    type Refusal = WalkRefused;

    fn name(&self) -> &'static str {
        "again"
    }

    fn awaits(&self) -> &'static str {
        "nothing"
    }

    fn deadline(&self) -> Deadline {
        Deadline {
            longest: 5 * SECOND,
            measure: "the tests' own",
        }
    }

    fn start(&mut self, _: &View, _: Instant) -> Result<Option<Request>, WalkRefused> {
        Ok(Some(walk_to(310)))
    }

    fn poll(&mut self, _: &View, _: Instant) -> Poll<WalkRefused> {
        Poll::Send(walk_to(310))
    }
}

#[test]
fn an_act_re_sending_without_end_ends_in_no_answer_after_its_most_requests() {
    let mut game = game();
    let outcome = game.run(Again, SECOND);
    assert!(
        matches!(outcome, Outcome::NoAnswer { awaited: "nothing", .. }),
        "{outcome:?}"
    );
    assert_eq!(game.sent().len(), 32);
}

#[test]
fn a_fight_interrupts_the_act() {
    let mut game = game();
    game.silence(is_walk);
    game.at(2 * SECOND, |view| view.context = Some(Context::Fight));
    assert_eq!(
        game.run(Walk { to: 310, legs: 1 }, SECOND),
        Outcome::Interrupted(Interruption::Fight)
    );
}

#[test]
fn an_erased_refusal_keeps_its_words_and_its_type() {
    let view = View {
        cell: Some(HELD),
        ..on_map()
    };
    let now = Instant::now();
    let (running, _) = Running::start(Walk { to: 310, legs: 1 }, &view, now).unwrap_or_else(|error| panic!("{error}"));
    let mut erased: Box<dyn AnyAct> = Box::new(running);
    assert_eq!((erased.name(), erased.awaits()), ("walk", "the walk's arrival"));
    let Step::Ended(Outcome::Refused(refused)) = erased.poll(&view, now) else {
        panic!("not refused");
    };
    assert_eq!((refused.act, refused.text.as_str()), ("walk", "held"));
    assert_eq!(refused.reason::<WalkRefused>(), Some(&WalkRefused::Held));
    assert_eq!(refused.reason::<String>(), None);
}
