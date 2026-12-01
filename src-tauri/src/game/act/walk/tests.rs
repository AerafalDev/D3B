//! The walk on the fake game of messages: the server's answers as the protocol decodes them, the character latching
//! them as the app does, the client confirming each walk shown.

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::*;
use crate::game::act::fake::FakeGame;
use crate::game::act::fake::client::{Echoes, cells_of, named, placed, refused, shown};
use crate::game::path::ground::tests::open_map;
use crate::protocol::Message;
use crate::protocol::game::{self, MapMovementConfirmResponse};

const ME: i64 = 4_242;
const MAP: i64 = 191_106_048;
const MS: Duration = Duration::from_millis(1);
const TICK: Duration = Duration::from_millis(50);

fn ground() -> Arc<Ground> {
    Arc::new(Ground::of(&open_map()))
}

fn walk_to(goal: u16) -> Walk {
    Walk::new(MAP, ground(), vec![goal], Vec::new())
}

fn game(echoes: Echoes) -> FakeGame {
    FakeGame::playing(ME, MAP, 300, echoes, Instant::now())
}

fn is_walk(request: &Request) -> bool {
    matches!(request, Request::MapMovementRequest(_))
}

/// The server walking the character along the request's cells, 30 ms after it.
fn walks(game: &mut FakeGame) {
    game.reply(is_walk, 30 * MS, |request, _| {
        vec![shown(ME, cells_of(request).unwrap_or_default())]
    });
}

/// The cells of each request sent.
fn sent_cells(game: &FakeGame) -> Vec<Vec<i32>> {
    game.sent()
        .iter()
        .map(|request| cells_of(request).unwrap_or_default())
        .collect()
}

fn confirm_response() -> Message {
    Message::MapMovementConfirmResponse(MapMovementConfirmResponse {})
}

#[test]
fn a_walk_arrives_once_the_client_confirmed_it() {
    let mut game = game(Echoes::default());
    walks(&mut game);
    assert_eq!(game.run(walk_to(302), TICK), Outcome::Done);
    assert_eq!(sent_cells(&game), [vec![300, 301, 302]]);
    assert_eq!(game.view().cell, Some(302));
    assert!(game.view().moves.confirmed.is_some());
}

#[test]
fn a_walk_already_there_sends_nothing() {
    let mut game = game(Echoes::default());
    assert_eq!(game.run(walk_to(300), TICK), Outcome::Done);
    assert_eq!(game.sent(), []);
}

#[test]
fn a_walk_held_by_the_server_on_its_goal_steps_aside_and_back() {
    // The client never confirmed the last walk, from 299 to 300: the server holds it (`main` D85, D89).
    let mut game = game(Echoes {
        confirm: None,
        ..Echoes::default()
    });
    game.hear(MS, shown(ME, vec![299, 300]));
    game.advance(Duration::from_secs(3));
    assert!(held(game.view()));
    game.echoes(Echoes::default());
    walks(&mut game);
    walks(&mut game);
    assert_eq!(game.run(walk_to(300), TICK), Outcome::Done);
    let legs = sent_cells(&game);
    assert_eq!(legs.len(), 2, "aside, then back: {legs:?}");
    assert_eq!((legs[0][0], legs[1].last().copied()), (300, Some(300)));
    assert!(!held(game.view()));
}

#[test]
fn a_walk_confirmed_by_the_client_but_not_yet_answered_is_not_held() {
    let mut game = game(Echoes::default());
    game.hear(MS, shown(ME, vec![299, 300]));
    // The client confirms at 0.5 s, the server answers 30 ms later: between, the walk is not the server's to hold.
    game.advance(510 * MS);
    assert!(game.view().moves.confirm_asked.is_some() && game.view().moves.confirmed.is_none());
    assert!(!held(game.view()));
}

#[test]
fn a_refusal_heard_before_the_walk_is_not_its_outcome() {
    let mut game = game(Echoes::default());
    game.hear(MS, refused(269)).hear(2 * MS, placed(MAP, ME, 300));
    game.advance(Duration::from_secs(1));
    walks(&mut game);
    assert_eq!(game.run(walk_to(302), TICK), Outcome::Done);
}

#[test]
fn the_players_own_walk_while_the_client_is_calm_interrupts_it() {
    // The server has not shown the walk yet: the client is calm, the walk reads the player's move itself.
    let mut game = game(Echoes::default());
    game.reply(is_walk, 100 * MS, |_, _| Vec::new());
    game.hear(
        20 * MS,
        Message::MapMovementRequest(game::MapMovementRequest::default()),
    );
    assert_eq!(game.run(walk_to(302), TICK), Outcome::Interrupted(Interruption::Player));
}

#[test]
fn a_walk_ending_where_the_last_ended_goes_in_two() {
    // The last walk shown ended on 305; the character was placed again on 300 since (`main` D260).
    let mut game = game(Echoes::default());
    game.hear(MS, shown(ME, vec![300, 301, 302, 303, 304, 305]));
    game.advance(Duration::from_secs(4));
    game.hear(MS, placed(MAP, ME, 300));
    game.advance(Duration::from_secs(1));
    walks(&mut game);
    walks(&mut game);
    assert_eq!(game.run(walk_to(305), TICK), Outcome::Done);
    assert_eq!(sent_cells(&game), [vec![300, 301, 302, 303, 304], vec![304, 305]]);
}

#[test]
fn a_walk_shown_refused_and_confirmed_in_one_batch_is_refused() {
    // `main` D517: the server showed the walk, refused it naming 269 and answered the confirmation, in one batch.
    let mut game = game(Echoes::default());
    game.reply(is_walk, 30 * MS, |request, _| {
        vec![
            shown(ME, cells_of(request).unwrap_or_default()),
            refused(269),
            confirm_response(),
        ]
    });
    assert_eq!(
        game.run(walk_to(302), TICK),
        Outcome::Refused(WalkRefused::Refused {
            at: Some(269),
            shown: true
        })
    );
    assert_eq!(game.view().cell, Some(269), "the server's last word");
}

#[test]
fn a_walk_refused_before_it_is_shown_is_refused() {
    let mut game = game(Echoes::default());
    game.reply(is_walk, 30 * MS, |_, _| vec![refused(300)]);
    assert_eq!(
        game.run(walk_to(302), TICK),
        Outcome::Refused(WalkRefused::Refused {
            at: Some(300),
            shown: false
        })
    );
}

#[test]
fn a_walk_the_client_never_confirms_has_no_answer_and_leaves_it_held() {
    let mut game = game(Echoes {
        confirm: None,
        ..Echoes::default()
    });
    walks(&mut game);
    let outcome = game.run(walk_to(302), TICK);
    assert!(matches!(outcome, Outcome::NoAnswer { .. }), "{outcome:?}");
    assert_eq!(game.view().cell, Some(302), "where the server has it (`main` D85)");
    assert!(held(game.view()));
}

#[test]
fn a_silent_server_ends_the_walk_with_no_answer_within_its_deadline() {
    let mut game = game(Echoes::default());
    let start = game.now();
    let outcome = game.run(walk_to(302), TICK);
    assert!(
        matches!(
            outcome,
            Outcome::NoAnswer {
                awaited: "the walk's arrival",
                ..
            }
        ),
        "{outcome:?}"
    );
    // Two steps east, walked: 510 ms each, one and a half times it, and a second.
    let deadline = Duration::from_millis(2 * 510 * 3 / 2 + 1_000);
    let waited = game.now().duration_since(start);
    assert!(waited > deadline && waited <= deadline + TICK, "{waited:?}");
}

#[test]
fn a_walk_the_server_cuts_ends_elsewhere() {
    // The server shows only the walk's first step, then answers the client's confirmation there (`main` D89).
    let mut game = game(Echoes::default());
    game.reply(is_walk, 30 * MS, |_, _| vec![shown(ME, vec![300, 301])]);
    assert_eq!(
        game.run(walk_to(302), TICK),
        Outcome::Refused(WalkRefused::Elsewhere { at: Some(301) })
    );
}

#[test]
fn a_map_named_while_it_walks_changes_maps() {
    let mut game = game(Echoes::default());
    game.reply(is_walk, 30 * MS, |request, _| {
        vec![shown(ME, cells_of(request).unwrap_or_default()), named(MAP + 1)]
    });
    assert_eq!(
        game.run(walk_to(302), TICK),
        Outcome::Refused(WalkRefused::MapChanged { to: MAP + 1 })
    );
}

#[test]
fn the_players_own_walk_interrupts_it() {
    let mut game = game(Echoes::default());
    game.hear(
        100 * MS,
        Message::MapMovementRequest(game::MapMovementRequest::default()),
    );
    assert_eq!(game.run(walk_to(302), TICK), Outcome::Interrupted(Interruption::Player));
}

#[test]
fn a_fight_interrupts_it() {
    let mut game = game(Echoes::default());
    game.hear(
        100 * MS,
        Message::ContextCreationEvent(game::ContextCreationEvent { context: 1 }),
    );
    assert_eq!(game.run(walk_to(302), TICK), Outcome::Interrupted(Interruption::Fight));
}

#[test]
fn a_walk_is_refused_before_sending_when_the_view_says_it_cannot_be() {
    let mut game = game(Echoes::default());
    let other = Walk::new(MAP + 1, ground(), vec![302], Vec::new());
    assert_eq!(
        game.run(other, TICK),
        Outcome::Refused(WalkRefused::OtherMap { on: Some(MAP) })
    );
    let mut map = open_map();
    map.flags[302] = 0;
    let nowhere = Walk::new(MAP, Arc::new(Ground::of(&map)), vec![302], Vec::new());
    assert_eq!(
        game.run(nowhere, TICK),
        Outcome::Refused(WalkRefused::NoWay(PathError::NoWay { from: 300 }))
    );
    assert_eq!(game.sent(), []);
    game.hear(
        MS,
        Message::ContextCreationEvent(game::ContextCreationEvent { context: 1 }),
    );
    game.advance(MS);
    assert_eq!(game.run(walk_to(302), TICK), Outcome::Refused(WalkRefused::InFight));
}

#[test]
fn a_walks_deadline_grows_with_its_steps_and_cites_its_measure() {
    let mut walk = walk_to(305);
    let short = walk.deadline().longest;
    let view = game(Echoes::default()).view().clone();
    let request = walk.start(&view, Instant::now());
    assert!(request.is_ok_and(|request| request.is_some()));
    let long = walk.deadline();
    // Five steps east, run: 5 times 204 ms, one and a half times it.
    assert_eq!(short, Duration::from_secs(1), "no leg yet");
    assert_eq!(long.longest, short + Duration::from_millis(5 * 204 * 3 / 2));
    assert!(long.measure.contains("captures"));
}

#[test]
fn a_refusal_out_of_fights_leaves_the_walk_held_until_a_walk_or_a_map_lets_it_go() {
    // `main` D464: the refusal names the held walk's first cell and says the server still holds it.
    let mut game = game(Echoes::default());
    game.hear(MS, refused(300));
    game.advance(Duration::from_secs(1));
    assert!(held(game.view()), "held after the refusal");
    walks(&mut game);
    walks(&mut game);
    assert_eq!(game.run(walk_to(300), TICK), Outcome::Done);
    assert_eq!(sent_cells(&game).len(), 2, "aside, then back");
    assert!(!held(game.view()), "a walk shown and answered lets it go");

    let mut game = self::game(Echoes::default());
    game.hear(MS, refused(300)).hear(2 * MS, placed(MAP, ME, 300));
    game.advance(Duration::from_secs(1));
    assert!(!held(game.view()), "placed again: the map's information lets it go");
}

#[test]
fn the_step_aside_leaves_out_the_cell_the_last_walk_ended_on() {
    // The last walk shown ended on 301, never confirmed, then refused naming 300: a step onto 301 would not be followed
    // (D260).
    let mut game = game(Echoes {
        confirm: None,
        ..Echoes::default()
    });
    game.hear(MS, shown(ME, vec![300, 301])).hear(2 * MS, refused(300));
    game.advance(Duration::from_secs(2));
    assert!(held(game.view()));
    game.echoes(Echoes::default());
    walks(&mut game);
    walks(&mut game);
    assert_eq!(game.run(walk_to(300), TICK), Outcome::Done);
    let legs = sent_cells(&game);
    assert_eq!(legs.len(), 2);
    assert_ne!(legs[0].last(), Some(&301), "{legs:?}");
}
