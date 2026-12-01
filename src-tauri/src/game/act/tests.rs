//! The contract on a test act walking to a cell, on the fake game's fixed clock: each outcome, the deadline counted
//! from the last request, and a refusal erased keeping its type.

use std::fmt;
use std::time::{Duration, Instant};

use super::fake::FakeGame;
use super::{Act, AnyAct, Deadline, Interruption, Outcome, Poll, Running, Step};
use crate::game::{Context, Heard, Shown, View};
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

/// The character's walk of `steps` steps shown at `at`, the `n`th latch heard.
fn walk_shown(view: &mut View, n: u64, at: Instant, steps: usize) {
    view.moves.shown = Some(Shown {
        heard: Heard { n, at },
        from: 300,
        to: 310,
        steps,
        map: Some(MAP),
        walked: Duration::from_millis(400) * u32::try_from(steps).unwrap_or(u32::MAX),
    });
}

#[test]
fn a_request_waits_while_the_client_has_a_walk_to_confirm_and_its_deadline_starts_when_sent() {
    let mut game = game();
    let start = game.now();
    // The first leg is shown at once, the client confirming it 3 s later: the second leg waits for it.
    game.answer(is_walk, SECOND / 2, move |view| {
        view.cell = Some(310);
        walk_shown(view, 1, start + SECOND / 2, 10);
    });
    game.at(3 * SECOND + SECOND / 2, move |view| {
        view.moves.confirm_asked = Some(Heard {
            n: 2,
            at: start + 3 * SECOND + SECOND / 2,
        });
    });
    // The second leg answered 4 s after it is sent: within the deadline of 5 s only if counted from the send.
    game.answer(is_walk, 4 * SECOND, |view| view.cell = Some(311));
    assert_eq!(game.run(Walk { to: 310, legs: 2 }, SECOND / 2), Outcome::Done);
    assert_eq!(game.sent(), [walk_to(310), walk_to(311)]);
    assert_eq!(game.now().duration_since(start), 7 * SECOND + SECOND / 2);
}

#[test]
fn an_act_starts_only_once_the_client_is_calm_and_says_what_it_waits_for() {
    let mut view = on_map();
    let now = Instant::now();
    view.arrival.placed = Some(Heard { n: 1, at: now });
    let (mut running, request) =
        Running::start(Walk { to: 310, legs: 1 }, &view, now).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(request, None, "the client draws the map");
    assert_eq!(running.awaiting(), "the client drawing the map");
    assert_eq!(running.poll(&view, now + SECOND / 4), Step::Pending);
    assert_eq!(running.poll(&view, now + SECOND / 2), Step::Send(walk_to(310)));
    assert_eq!(running.awaiting(), "the walk's arrival");
}

#[test]
fn an_act_started_once_calm_is_refused_at_that_poll() {
    let now = Instant::now();
    let mut view = View::default();
    view.arrival.placed = Some(Heard { n: 1, at: now });
    let (mut running, request) =
        Running::start(Walk { to: 310, legs: 1 }, &view, now).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(request, None);
    assert_eq!(
        running.poll(&view, now + SECOND),
        Step::Ended(Outcome::Refused(WalkRefused::NoMap))
    );
}

#[test]
fn a_fight_while_the_client_is_busy_interrupts_the_act_and_nothing_stale_is_sent() {
    let mut game = game();
    let start = game.now();
    // The first leg is shown as a walk of 30 steps, whose confirmation the client may take 19 s to send; a fight
    // starts at 1 s, its walks not latched, so the window runs on.
    game.answer(is_walk, SECOND / 5, move |view| {
        view.cell = Some(310);
        walk_shown(view, 1, start + SECOND / 5, 30);
    });
    game.at(SECOND, |view| view.context = Some(Context::Fight));
    let outcome = game.run(Walk { to: 310, legs: 2 }, SECOND / 5);
    assert_eq!(outcome, Outcome::Interrupted(Interruption::Fight));
    assert_eq!(game.sent(), [walk_to(310)], "the second leg never sent");
}

#[test]
fn a_client_kept_busy_without_end_ends_the_act_with_no_answer_naming_its_reflex() {
    let mut game = game();
    let start = game.now();
    // The player walks every half second: each walk shown opens a new window before the last ends.
    for n in 1..=40_u32 {
        let at = start + SECOND / 2 * n;
        game.at(SECOND / 2 * n, move |view| walk_shown(view, u64::from(n), at, 2));
    }
    let outcome = game.run(Walk { to: 310, legs: 1 }, SECOND / 2);
    assert_eq!(
        outcome,
        Outcome::NoAnswer {
            awaited: "the client's walk confirmation",
            waited: 5 * SECOND + SECOND / 2
        }
    );
    assert_eq!(game.sent(), [walk_to(310)], "its one walk, then the client never calm");
}

#[test]
fn the_players_move_while_the_client_is_busy_interrupts_the_act() {
    let mut game = game();
    let start = game.now();
    game.answer(is_walk, SECOND / 5, move |view| {
        view.cell = Some(310);
        walk_shown(view, 1, start + SECOND / 5, 30);
    });
    // The player clicks a cell 1 s in: the client's own walk.
    game.at(SECOND, move |view| {
        view.moves.client_moved = Some(Heard {
            n: 2,
            at: start + SECOND,
        });
    });
    let outcome = game.run(Walk { to: 310, legs: 2 }, SECOND / 5);
    assert_eq!(outcome, Outcome::Interrupted(Interruption::Player));
    assert_eq!(game.sent(), [walk_to(310)], "the second leg never sent");
}

#[test]
fn the_players_move_before_the_act_does_not_interrupt_it() {
    let mut view = on_map();
    let now = Instant::now();
    view.moves.client_moved = Some(Heard { n: 1, at: now });
    view.arrival.placed = Some(Heard { n: 2, at: now });
    let (mut running, _) =
        Running::start(Walk { to: 310, legs: 1 }, &view, now).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        running.poll(&view, now + SECOND / 4),
        Step::Pending,
        "the client draws the map"
    );
    assert_eq!(running.poll(&view, now + SECOND / 2), Step::Send(walk_to(310)));
}

#[test]
fn on_a_game_of_messages_a_second_leg_waits_for_the_clients_confirmation() {
    use super::fake::client::{Echoes, cells_of, shown};
    const ME: i64 = 4_242;
    let mut game = FakeGame::playing(ME, MAP, 300, Echoes::default(), Instant::now());
    let start = game.now();
    // The test act's requests name only their end: the server lists the walk from where the character stands.
    let walks = |request: &Request, view: &View| {
        let mut cells: Vec<i32> = view.cell.into_iter().collect();
        cells.extend(cells_of(request).unwrap_or_default());
        vec![shown(ME, cells)]
    };
    game.reply(is_walk, SECOND / 10, walks);
    game.reply(is_walk, SECOND / 10, walks);
    // Each leg is one step east: shown 0.1 s after, confirmed by the client 0.5 s later.
    assert_eq!(game.run(Walk { to: 301, legs: 2 }, SECOND / 10), Outcome::Done);
    assert_eq!(game.sent(), [walk_to(301), walk_to(302)]);
    assert_eq!(game.view().cell, Some(302));
    assert!(
        game.now().duration_since(start) >= SECOND + SECOND / 5,
        "each leg waited for its confirmation"
    );
}

#[test]
fn an_act_not_started_waits_out_a_long_reflex_beyond_its_own_deadline() {
    // The player's walk of 30 steps was just shown: the client may confirm it within 19 s, longer than the act's 5 s.
    let mut game = game();
    let start = game.now();
    game.at(SECOND / 10, move |view| walk_shown(view, 1, start + SECOND / 10, 30));
    game.advance(SECOND / 10);
    game.at(8 * SECOND, move |view| {
        view.moves.confirm_asked = Some(Heard {
            n: 2,
            at: start + 8 * SECOND,
        });
    });
    game.answer(is_walk, SECOND, |view| view.cell = Some(310));
    assert_eq!(game.run(Walk { to: 310, legs: 1 }, SECOND / 2), Outcome::Done);
    assert_eq!(game.sent(), [walk_to(310)]);
}
