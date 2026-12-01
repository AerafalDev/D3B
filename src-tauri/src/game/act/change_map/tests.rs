//! The map change on the fake game of messages: the server names the new map, the client asks what is on it, the
//! character is placed.

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::*;
use crate::game::act::fake::FakeGame;
use crate::game::act::fake::client::{Echoes, cells_of, named, refused, shown};
use crate::game::path::ground::tests::open_map;
use crate::protocol::Message;
use crate::protocol::game::{self, MapMovementConfirmResponse};

const ME: i64 = 4_242;
const MAP: i64 = 191_106_048;
const NEXT: i64 = 191_106_049;
const MS: Duration = Duration::from_millis(1);
const TICK: Duration = Duration::from_millis(50);

fn ground() -> Arc<Ground> {
    Arc::new(Ground::of(&open_map()))
}

fn game(echoes: Echoes) -> FakeGame {
    let mut game = FakeGame::playing(ME, MAP, 300, echoes, Instant::now());
    game.lands_on(110);
    game
}

fn scroll(exits: Vec<u16>) -> ChangeMap {
    ChangeMap::scroll(MAP, ground(), exits, Vec::new(), NEXT, NEXT)
}

fn is_walk(request: &Request) -> bool {
    matches!(request, Request::MapMovementRequest(_))
}

fn is_change(request: &Request) -> bool {
    matches!(request, Request::MapChangeRequest(_))
}

/// The server walking the character along the request's cells, 30 ms after it.
fn walks(game: &mut FakeGame) {
    game.reply(is_walk, 30 * MS, |request, _| {
        vec![shown(ME, cells_of(request).unwrap_or_default())]
    });
}

/// The server naming `map` 30 ms after the change asked.
fn names(game: &mut FakeGame, map: i64) {
    game.reply(is_change, 30 * MS, move |_, _| vec![named(map)]);
}

fn asked(map: i64) -> Request {
    Request::MapChangeRequest(game::MapChangeRequest {
        flag_1: false,
        map_id: i32::try_from(map).unwrap_or_default(),
    })
}

fn confirm_response() -> Message {
    Message::MapMovementConfirmResponse(MapMovementConfirmResponse {})
}

#[test]
fn a_scroll_walks_to_the_edge_asks_and_arrives() {
    let mut game = game(Echoes::default());
    walks(&mut game);
    names(&mut game, NEXT);
    assert_eq!(game.run(scroll(vec![302]), TICK), Outcome::Done);
    let sent = game.sent();
    assert_eq!(sent.len(), 2);
    assert_eq!(cells_of(&sent[0]), Some(vec![300, 301, 302]));
    assert_eq!(sent[1], asked(NEXT));
    assert_eq!((game.view().map_id, game.view().cell), (Some(NEXT), Some(110)));
}

#[test]
fn a_scroll_from_a_cell_of_the_edge_asks_at_once() {
    let mut game = game(Echoes::default());
    names(&mut game, NEXT);
    assert_eq!(game.run(scroll(vec![300]), TICK), Outcome::Done);
    assert_eq!(game.sent(), [asked(NEXT)]);
}

#[test]
fn a_map_action_is_taken_by_walking_onto_its_cell() {
    // Once the walk is confirmed, the server names the new map then answers the confirmation, in one millisecond
    // (`main` D73): the client asks nothing of the change.
    let mut game = game(Echoes {
        confirm: None,
        ..Echoes::default()
    });
    game.reply(is_walk, 30 * MS, |request, _| {
        vec![shown(ME, cells_of(request).unwrap_or_default())]
    });
    game.hear(
        600 * MS,
        Message::MapMovementConfirmRequest(game::MapMovementConfirmRequest::default()),
    )
    .hear(630 * MS, named(NEXT))
    .hear(630 * MS, confirm_response());
    let action = ChangeMap::action(MAP, ground(), 302, vec![302, 400], NEXT);
    assert_eq!(game.run(action, TICK), Outcome::Done);
    assert_eq!(game.sent().len(), 1, "the walk only");
    assert_eq!(game.view().map_id, Some(NEXT));
}

#[test]
fn a_map_action_on_its_cell_steps_off_and_on() {
    let mut game = game(Echoes::default());
    walks(&mut game);
    game.reply(is_walk, 30 * MS, |request, _| {
        vec![shown(ME, cells_of(request).unwrap_or_default()), named(NEXT)]
    });
    let action = ChangeMap::action(MAP, ground(), 300, Vec::new(), NEXT);
    assert_eq!(game.run(action, TICK), Outcome::Done);
    let legs: Vec<_> = game.sent().iter().filter_map(cells_of).collect();
    assert_eq!(legs.len(), 2, "off, then on: {legs:?}");
    assert_eq!(legs[1].last(), Some(&300));
}

#[test]
fn a_map_named_on_the_way_to_the_edge_arrives_without_asking() {
    // A map action's cell next to the edge moved the character (`main` D73).
    let mut game = game(Echoes::default());
    game.reply(is_walk, 30 * MS, |request, _| {
        vec![shown(ME, cells_of(request).unwrap_or_default()), named(NEXT)]
    });
    assert_eq!(game.run(scroll(vec![302]), TICK), Outcome::Done);
    assert_eq!(game.sent().len(), 1, "no map change asked");
}

#[test]
fn a_scroll_landing_on_another_map_ends_elsewhere() {
    let mut game = game(Echoes::default());
    names(&mut game, NEXT + 7);
    assert_eq!(
        game.run(scroll(vec![300]), TICK),
        Outcome::Refused(ChangeMapRefused::Elsewhere { map: Some(NEXT + 7) })
    );
}

#[test]
fn a_change_the_server_ignores_has_no_answer_after_three_seconds() {
    let mut game = game(Echoes::default());
    let start = game.now();
    let outcome = game.run(scroll(vec![300]), TICK);
    assert!(
        matches!(
            outcome,
            Outcome::NoAnswer {
                awaited: "the new map",
                ..
            }
        ),
        "{outcome:?}"
    );
    let waited = game.now().duration_since(start);
    assert!(
        waited > Duration::from_secs(3) && waited <= Duration::from_secs(3) + TICK,
        "{waited:?}"
    );
}

#[test]
fn a_new_map_never_placed_has_no_answer() {
    let mut game = game(Echoes {
        information: None,
        ..Echoes::default()
    });
    names(&mut game, NEXT);
    let outcome = game.run(scroll(vec![300]), TICK);
    assert!(
        matches!(
            outcome,
            Outcome::NoAnswer {
                awaited: "the character placed on the new map",
                ..
            }
        ),
        "{outcome:?}"
    );
}

#[test]
fn a_map_action_walked_onto_without_a_new_map_stayed() {
    let mut game = game(Echoes::default());
    walks(&mut game);
    let action = ChangeMap::action(MAP, ground(), 302, Vec::new(), NEXT);
    assert_eq!(game.run(action, TICK), Outcome::Refused(ChangeMapRefused::Stayed));
}

#[test]
fn a_change_is_refused_before_sending_when_the_view_says_it_cannot_be() {
    let mut game = game(Echoes::default());
    assert_eq!(
        game.run(scroll(Vec::new()), TICK),
        Outcome::Refused(ChangeMapRefused::NoExit)
    );
    let other = ChangeMap::scroll(MAP + 1, ground(), vec![302], Vec::new(), NEXT, NEXT);
    assert_eq!(
        game.run(other, TICK),
        Outcome::Refused(ChangeMapRefused::OtherMap { on: Some(MAP) })
    );
    assert_eq!(game.sent(), []);
}

#[test]
fn a_fight_while_it_waits_for_the_new_map_interrupts_it() {
    let mut game = game(Echoes::default());
    game.hear(
        500 * MS,
        Message::ContextCreationEvent(game::ContextCreationEvent { context: 1 }),
    );
    assert_eq!(
        game.run(scroll(vec![300]), TICK),
        Outcome::Interrupted(Interruption::Fight)
    );
}

#[test]
fn its_deadlines_cite_their_measure() {
    let mut change = scroll(vec![300]);
    let view = game(Echoes::default()).view().clone();
    assert!(
        change
            .start(&view, Instant::now())
            .is_ok_and(|request| request == Some(asked(NEXT)))
    );
    let deadline = change.deadline();
    assert_eq!(deadline.longest, Duration::from_secs(3));
    assert!(deadline.measure.contains("`main` D73"));
}

#[test]
fn a_map_action_at_the_end_of_a_long_walk_has_ten_seconds_from_the_map_named() {
    // Walked from 300 to the action's cell 0: the client confirms at 9.2 s, the map is named then, the client asks
    // 0.7 s later and draws the map: placed past 10 s after the walk's request, well within 10 s of the naming.
    let mut game = game(Echoes {
        confirm: None,
        ..Echoes::default()
    });
    game.reply(is_walk, 30 * MS, |request, _| {
        vec![shown(ME, cells_of(request).unwrap_or_default())]
    });
    let confirmed = Duration::from_millis(9_200);
    game.hear(
        confirmed,
        Message::MapMovementConfirmRequest(game::MapMovementConfirmRequest::default()),
    )
    .hear(confirmed + 30 * MS, named(NEXT))
    .hear(confirmed + 30 * MS, confirm_response());
    let start = game.now();
    let action = ChangeMap::action(MAP, ground(), 0, Vec::new(), NEXT);
    assert_eq!(game.run(action, TICK), Outcome::Done);
    let steps = cells_of(&game.sent()[0]).map_or(0, |cells| cells.len() - 1);
    assert!(
        steps >= 17,
        "a walk the client may take 9.2 s to confirm: {steps} steps"
    );
    assert!(game.now().duration_since(start) > Duration::from_secs(10));
}

#[test]
fn a_walk_refused_on_the_way_refuses_the_change() {
    let mut game = game(Echoes::default());
    game.reply(is_walk, 30 * MS, |_, _| vec![refused(300)]);
    assert_eq!(
        game.run(scroll(vec![302]), TICK),
        Outcome::Refused(ChangeMapRefused::Walk(WalkRefused::Refused {
            at: Some(300),
            shown: false
        }))
    );
}

#[test]
fn a_change_answered_by_a_walks_refusal_is_refused() {
    // Measured once after a walk the client never confirmed (`main` D73).
    let mut game = game(Echoes::default());
    game.reply(is_change, 30 * MS, |_, _| vec![refused(300)]);
    assert_eq!(
        game.run(scroll(vec![300]), TICK),
        Outcome::Refused(ChangeMapRefused::Walk(WalkRefused::Refused {
            at: Some(300),
            shown: false
        }))
    );
}

#[test]
fn the_players_own_move_while_it_waits_for_the_map_interrupts_it() {
    let mut game = game(Echoes::default());
    game.hear(
        100 * MS,
        Message::MapMovementRequest(game::MapMovementRequest::default()),
    );
    assert_eq!(
        game.run(scroll(vec![300]), TICK),
        Outcome::Interrupted(Interruption::Player)
    );
}

#[test]
fn the_map_it_leaves_named_again_is_no_arrival() {
    let mut game = game(Echoes::default());
    game.reply(is_change, 30 * MS, |_, _| vec![named(MAP)]);
    let outcome = game.run(scroll(vec![300]), TICK);
    assert!(
        matches!(
            outcome,
            Outcome::NoAnswer {
                awaited: "the new map",
                ..
            }
        ),
        "{outcome:?}"
    );
}

#[test]
fn a_map_no_request_can_carry_is_refused_before_sending() {
    let mut game = game(Echoes::default());
    let far = i64::from(i32::MAX) + 1;
    let change = ChangeMap::scroll(MAP, ground(), vec![300], Vec::new(), far, far);
    assert_eq!(
        game.run(change, TICK),
        Outcome::Refused(ChangeMapRefused::NoSuchMap { map: far })
    );
    assert_eq!(game.sent(), []);
}

#[test]
fn a_change_refused_from_the_exit_steps_aside_before_it_is_asked_again() {
    // `main` D464: the follower asked its change from the exit 213 times, each refused naming that cell, never sending
    // the walk that lets the held character go.
    let mut game = game(Echoes::default());
    game.reply(is_change, 30 * MS, |_, _| vec![refused(300)]);
    assert_eq!(
        game.run(scroll(vec![300]), TICK),
        Outcome::Refused(ChangeMapRefused::Walk(WalkRefused::Refused {
            at: Some(300),
            shown: false
        }))
    );
    walks(&mut game);
    walks(&mut game);
    names(&mut game, NEXT);
    assert_eq!(game.run(scroll(vec![300]), TICK), Outcome::Done);
    let sent = game.sent();
    assert_eq!(sent.len(), 4, "asked, refused; aside, back, asked: {sent:?}");
    assert!(is_walk(&sent[1]) && is_walk(&sent[2]));
    assert_eq!(sent[3], asked(NEXT));
}
