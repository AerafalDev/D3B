use std::time::{Duration, Instant};

use super::*;
use crate::game::{Character, View};
use crate::protocol::Message;
use crate::protocol::game::{
    self, Actor, ActorDisposition, Character as Chosen, CharacterBasics,
    character_selection_event::Result as Selection, character_selection_event::Success,
};

const ME: i64 = 1_234_567;
const MAP: i64 = 191_105_026;

fn chosen() -> Message {
    Message::CharacterSelectionEvent(game::CharacterSelectionEvent {
        result: Some(Selection::Success(Success {
            character: Some(Chosen {
                id: ME,
                basics: Some(CharacterBasics {
                    level: Some(42),
                    name: "Lyra".into(),
                    look: None,
                }),
            }),
        })),
    })
}

fn placed(map_id: i64, actor: i64, cell: i32) -> Message {
    Message::MapInformationEvent(game::MapInformationEvent {
        actors: vec![Actor {
            id: actor,
            disposition: Some(ActorDisposition {
                cell_id: Some(cell),
                direction: 1,
            }),
            information: None,
        }],
        map_id,
        ..Default::default()
    })
}

fn named(map_id: i64) -> Message {
    Message::MapCurrentEvent(game::MapCurrentEvent { map_id })
}

fn shown(actor_id: i64, cells: &[i32]) -> Message {
    Message::MapMovementEvent(game::MapMovementEvent {
        cells: cells.to_vec(),
        actor_id,
    })
}

/// The server's refusal naming `cell`, its coordinates as the server writes them.
fn refused(cell: i32) -> Message {
    let (row, column) = (cell / 14, cell % 14);
    Message::MapMovementRefusedEvent(game::MapMovementRefusedEvent {
        x: column + (row + 1) / 2,
        y: column - row / 2,
    })
}

fn confirmed() -> Message {
    Message::MapMovementConfirmResponse(game::MapMovementConfirmResponse {})
}

fn confirm_asked() -> Message {
    Message::MapMovementConfirmRequest(game::MapMovementConfirmRequest::default())
}

fn client_walks() -> Message {
    Message::MapMovementRequest(game::MapMovementRequest::default())
}

fn client_cancels() -> Message {
    Message::MapMovementCancelRequest(game::MapMovementCancelRequest { cell_id: 301 })
}

fn client_changes_map() -> Message {
    Message::MapChangeRequest(game::MapChangeRequest::default())
}

fn information_asked() -> Message {
    Message::MapInformationRequest(game::MapInformationRequest { map_id: MAP })
}

/// The character chosen and placed on cell 300 of [`MAP`], then fed `messages` in one batch, all at `at`.
fn after(messages: &[Message], at: Instant) -> View {
    let mut character = Character::default();
    for message in [chosen(), named(MAP), placed(MAP, ME, 300)].iter().chain(messages) {
        character.apply(message, at, 0);
    }
    character.view(at, 0)
}

#[test]
fn every_cell_comes_back_from_its_coordinates() {
    for cell in 0..560 {
        let Message::MapMovementRefusedEvent(event) = refused(cell) else {
            unreachable!("a refusal")
        };
        assert_eq!(cell_at(event.x, event.y), Some(cell), "cell {cell}");
    }
}

#[test]
fn coordinates_off_the_map_name_no_cell() {
    // Row 0, column 14: east of the last column.
    assert_eq!(cell_at(14, 14), None);
    // Row 40, column 0: below the last row.
    assert_eq!(cell_at(20, -20), None);
    assert_eq!(cell_at(0, 1), None, "a row before the first");
    assert_eq!(cell_at(i32::MIN, i32::MAX), None, "no overflow");
}

#[test]
fn a_walk_shown_then_confirmed_ends_on_its_last_cell() {
    let at = Instant::now();
    let view = after(&[shown(ME, &[300, 314, 328]), confirm_asked(), confirmed()], at);

    let shown = view.moves.shown.unwrap_or_else(|| panic!("the walk shown"));
    assert_eq!((shown.from, shown.to, shown.steps, shown.map), (300, 328, 2, Some(MAP)));
    // Two diagonal steps from an odd row (+14 south-west, then +14 south-east), walked: 480 ms each.
    assert_eq!(shown.walked, Duration::from_millis(960));
    let confirmed = view.moves.confirmed.unwrap_or_else(|| panic!("its confirmation"));
    assert!(confirmed.after(Some(shown.heard)));
    assert!(
        view.moves
            .confirm_asked
            .is_some_and(|asked| asked.after(Some(shown.heard)))
    );
    assert_eq!(view.moves.refused, None);
    assert_eq!(view.cell, Some(328));
}

#[test]
fn a_walk_shown_refused_and_confirmed_in_one_batch_stands_where_the_refusal_says() {
    // D517: the server showed the walk, refused it naming another cell, and answered the confirmation, all in one
    // batch. The refusal comes after the walk, so the server's last word is its cell.
    let at = Instant::now();
    let view = after(&[shown(ME, &[300, 314, 328]), refused(269), confirmed()], at);

    let (shown, refusal) = (
        view.moves.shown.unwrap_or_else(|| panic!("shown")),
        view.moves.refused.unwrap_or_else(|| panic!("refused")),
    );
    assert!(
        refusal.heard.after(Some(shown.heard)),
        "the batch's order is kept within one instant"
    );
    assert_eq!(refusal.cell, Some(269));
    assert_eq!(view.cell, Some(269));
}

#[test]
fn a_refusal_alone_places_the_character_on_its_cell() {
    let view = after(&[refused(541)], Instant::now());
    assert_eq!(view.moves.shown, None);
    assert_eq!(view.cell, Some(541));
}

#[test]
fn a_walk_never_confirmed_leaves_the_character_on_its_last_cell() {
    // D85: the server has the character at the walk's end.
    let view = after(&[shown(ME, &[300, 301])], Instant::now());
    assert_eq!(view.moves.confirmed, None);
    assert_eq!(view.cell, Some(301));
}

#[test]
fn another_actors_walk_is_not_the_characters() {
    let view = after(&[shown(ME + 1, &[10, 11])], Instant::now());
    assert_eq!(view.moves.shown, None);
}

#[test]
fn the_clients_own_walk_is_latched_apart_from_its_echoes() {
    let at = Instant::now();
    let view = after(&[client_walks(), shown(ME, &[300, 301]), confirm_asked()], at);
    let (moved, shown) = (
        view.moves.client_moved.unwrap_or_else(|| panic!("the client's walk")),
        view.moves.shown.unwrap_or_else(|| panic!("shown")),
    );
    assert!(shown.heard.after(Some(moved)));
}

#[test]
fn an_arrival_is_named_asked_then_placed_in_order() {
    let start = Instant::now();
    let mut character = Character::default();
    character.apply(&chosen(), start, 0);
    character.apply(&named(MAP), start, 0);
    character.apply(&information_asked(), start + Duration::from_millis(700), 0);
    character.apply(&placed(MAP, ME, 200), start + Duration::from_millis(750), 0);
    let arrival = character.view(start, 0).arrival;

    let named = arrival.named.unwrap_or_else(|| panic!("named"));
    assert_eq!(named.map, MAP);
    let asked = arrival.asked.unwrap_or_else(|| panic!("asked"));
    let placed = arrival.placed.unwrap_or_else(|| panic!("placed"));
    assert!(asked.after(Some(named.heard)) && placed.after(Some(asked)));
    assert_eq!(placed.at, start + Duration::from_millis(750));
}

#[test]
fn a_maps_information_without_the_character_does_not_place_it() {
    let start = Instant::now();
    let mut character = Character::default();
    character.apply(&chosen(), start, 0);
    character.apply(&placed(MAP, ME + 1, 200), start, 0);
    assert_eq!(character.view(start, 0).arrival.placed, None);
}

#[test]
fn a_fights_walks_and_refusals_are_not_the_maps() {
    let at = Instant::now();
    let fight = Message::ContextCreationEvent(game::ContextCreationEvent { context: 1 });
    let view = after(
        &[
            fight,
            shown(ME, &[300, 301]),
            refused(10),
            confirm_asked(),
            confirmed(),
            client_walks(),
            client_cancels(),
            client_changes_map(),
        ],
        at,
    );
    assert_eq!(view.moves, Moves::default());
    assert_eq!(view.cell, None, "a fight's cells are not read");
}

#[test]
fn a_new_selection_clears_the_latches_but_not_their_rank() {
    let at = Instant::now();
    let mut character = Character::default();
    for message in [chosen(), named(MAP), shown(ME, &[300, 301])] {
        character.apply(&message, at, 0);
    }
    let before = character
        .view(at, 0)
        .moves
        .shown
        .unwrap_or_else(|| panic!("shown"))
        .heard;
    character.apply(&chosen(), at, 0);
    assert_eq!(character.view(at, 0).moves, Moves::default());
    character.apply(&named(MAP), at, 0);
    let named = character.view(at, 0).arrival.named.unwrap_or_else(|| panic!("named"));
    assert!(named.heard.after(Some(before)));
}

#[test]
fn heard_after_nothing_is_after() {
    let heard = Heard {
        n: 1,
        at: Instant::now(),
    };
    assert!(heard.after(None));
    assert!(!heard.after(Some(heard)));
}

#[test]
fn the_clients_cancel_and_map_change_are_its_own_moves() {
    let at = Instant::now();
    for message in [client_cancels(), client_changes_map()] {
        let view = after(std::slice::from_ref(&message), at);
        assert!(view.moves.client_moved.is_some(), "{message:?}");
        assert_eq!(view.moves.shown, None);
    }
}
