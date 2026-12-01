use std::time::{Duration, Instant};

use super::client::{Echoes, cells_of, named, refused, shown};
use super::*;
use crate::game::act::reflexes::calm;
use crate::protocol::game::{self, MapMovementRequest};

const ME: i64 = 4_242;
const MAP: i64 = 191_106_048;
const MS: Duration = Duration::from_millis(1);

fn game(echoes: Echoes) -> FakeGame {
    FakeGame::playing(ME, MAP, 300, echoes, Instant::now())
}

fn walk(keys: Vec<i32>) -> Request {
    Request::MapMovementRequest(MapMovementRequest {
        key_movements: keys,
        map_id: MAP,
        flag_3: false,
    })
}

fn is_walk(request: &Request) -> bool {
    matches!(request, Request::MapMovementRequest(_))
}

/// The server walking the character along the cells the request asks.
fn walks(request: &Request, _: &View) -> Vec<Message> {
    vec![shown(ME, cells_of(request).unwrap_or_default())]
}

#[test]
fn a_game_played_starts_placed_and_calm() {
    let game = game(Echoes::default());
    let view = game.view();
    assert_eq!((view.map_id, view.cell), (Some(MAP), Some(300)));
    assert_eq!(view.who.as_ref().map(|who| who.id), Some(ME));
    assert_eq!(calm(view, game.now()), Ok(()));
}

#[test]
fn a_walk_shown_is_confirmed_by_the_client_and_answered() {
    let mut game = game(Echoes::default());
    game.reply(is_walk, 30 * MS, walks);
    // East twice from 300: its start turning east, its end arriving east.
    game.send(walk(vec![300, 302]));
    game.advance(30 * MS);
    let moves = game.view().moves;
    assert_eq!(
        moves.shown.map(|shown| (shown.from, shown.to, shown.steps)),
        Some((300, 302, 2))
    );
    assert_eq!(moves.confirm_asked, None, "not yet");

    game.advance(500 * MS);
    assert!(game.view().moves.confirm_asked.is_some(), "confirmed 0.5 s after");
    assert_eq!(game.view().moves.confirmed, None);
    game.advance(30 * MS);
    assert!(game.view().moves.confirmed.is_some(), "answered 30 ms after");
    assert_eq!(game.view().cell, Some(302));
}

#[test]
fn a_client_that_never_confirms_leaves_the_walk_unconfirmed() {
    let mut game = game(Echoes {
        confirm: None,
        ..Echoes::default()
    });
    game.reply(is_walk, 30 * MS, walks);
    game.send(walk(vec![300, 302]));
    game.advance(Duration::from_secs(10));
    assert!(game.view().moves.shown.is_some());
    assert_eq!(game.view().moves.confirm_asked, None);
    assert_eq!(game.view().cell, Some(302), "where the server has it");
}

#[test]
fn a_map_named_is_asked_about_then_the_character_placed_where_it_lands() {
    let mut game = game(Echoes::default());
    game.lands_on(410).hear(100 * MS, named(MAP + 1));
    game.advance(100 * MS);
    assert_eq!(game.view().arrival.named.map(|named| named.map), Some(MAP + 1));
    assert_eq!(game.view().cell, None, "a new map, no cell yet");
    game.advance(700 * MS);
    assert!(game.view().arrival.asked.is_some());
    game.advance(50 * MS);
    assert_eq!(game.view().cell, Some(410));
    let placed = game.view().arrival.placed.unwrap_or_else(|| panic!("placed"));
    assert_eq!(placed.at, game.now());
}

#[test]
fn a_batch_keeps_its_order_and_the_refusal_is_the_last_word() {
    let mut game = game(Echoes::default());
    game.reply(is_walk, 30 * MS, |request, _| {
        vec![
            shown(ME, cells_of(request).unwrap_or_default()),
            refused(269),
            Message::MapMovementConfirmResponse(game::MapMovementConfirmResponse {}),
        ]
    });
    game.send(walk(vec![300, 302]));
    game.advance(30 * MS);
    let moves = game.view().moves;
    let (shown, refusal) = (
        moves.shown.unwrap_or_else(|| panic!("shown")),
        moves.refused.unwrap_or_else(|| panic!("refused")),
    );
    assert!(refusal.heard.after(Some(shown.heard)));
    assert_eq!(game.view().cell, Some(269));
}

#[test]
fn a_walk_requests_turns_give_back_its_cells() {
    // From 300 (row 21, odd) east to 302, then south-east (1): 302 + 15 = 317 on an even row, then 317 + 14 = 331.
    let keys = vec![300, (1 << 12) + 302, (1 << 12) + 331];
    assert_eq!(cells_of(&walk(keys)), Some(vec![300, 301, 302, 317, 331]));
    assert_eq!(
        cells_of(&walk(vec![4 << 12, 5])),
        None,
        "west from cell 0 leaves the map"
    );
    assert_eq!(cells_of(&walk(Vec::new())), None);
    assert_eq!(cells_of(&walk(vec![4_000])), None, "no cell of a map");
    assert_eq!(
        cells_of(&walk(vec![(1 << 12) + 300, 305])),
        None,
        "south-east from 300 never reaches 305"
    );
}

#[test]
#[should_panic(expected = "a game of messages changes by messages")]
fn a_game_of_messages_refuses_a_change_of_its_view() {
    let mut game = game(Echoes::default());
    game.at(MS, |view| view.cell = Some(1));
    game.advance(MS);
}
