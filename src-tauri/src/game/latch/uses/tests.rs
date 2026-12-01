use std::time::{Duration, Instant};

use super::*;
use crate::game::{Character, View};
use crate::protocol::Message;
use crate::protocol::game;

const ME: i64 = 1_234_567;

fn chosen() -> Message {
    Message::CharacterSelectionEvent(game::CharacterSelectionEvent {
        result: Some(game::character_selection_event::Result::Success(
            game::character_selection_event::Success {
                character: Some(game::Character { id: ME, basics: None }),
            },
        )),
    })
}

fn used_by(actor: i64, element: i32) -> Message {
    Message::InteractiveUsedEvent(game::InteractiveUsedEvent {
        element_id: element,
        duration: 30,
        actor_id: actor,
        skill_id: 24,
    })
}

fn ended(element: i32) -> Message {
    Message::InteractiveUseEndedEvent(game::InteractiveUseEndedEvent {
        element_id: element,
        skill_id: 24,
    })
}

fn refused(element: i32) -> Message {
    Message::InteractiveUseErrorEvent(game::InteractiveUseErrorEvent {
        element_id: element,
        skill_instance_id: 7,
    })
}

fn asked(element: i32) -> Message {
    Message::InteractiveUseRequest(game::InteractiveUseRequest {
        skill_instance_id: 7,
        number_2: None,
        element_id: element,
    })
}

/// The character chosen, then fed `messages` in one batch at `at`.
fn after(messages: &[Message], at: Instant) -> View {
    let mut character = Character::default();
    for message in std::iter::once(&chosen()).chain(messages) {
        character.apply(message, at, 0);
    }
    character.view(at, 0)
}

#[test]
fn the_characters_use_starts_and_ends_in_order() {
    let view = after(&[used_by(ME, 501), ended(501)], Instant::now());
    let used = view.uses.used.unwrap_or_else(|| panic!("started"));
    assert_eq!(
        (used.element, used.skill, used.lasts),
        (501, 24, Duration::from_secs(3)),
        "30 tenths of a second"
    );
    let ended = view.uses.ended.unwrap_or_else(|| panic!("ended"));
    assert!(ended.after(Some(used.heard)));
}

#[test]
fn another_actors_use_and_the_end_of_another_element_are_not_the_characters() {
    let view = after(&[used_by(ME + 1, 501), ended(501)], Instant::now());
    assert_eq!(view.uses, Uses::default());
    let view = after(&[used_by(ME, 501), ended(502)], Instant::now());
    assert!(view.uses.used.is_some());
    assert_eq!(view.uses.ended, None, "another element's use ended");
}

#[test]
fn a_refusal_is_latched_with_its_element() {
    let view = after(&[asked(501), refused(501)], Instant::now());
    let refusal = view.uses.refused.unwrap_or_else(|| panic!("refused"));
    assert_eq!(refusal.element, 501);
    assert!(
        view.moves
            .client_moved
            .is_some_and(|asked| refusal.heard.after(Some(asked)))
    );
}

#[test]
fn the_clients_own_use_is_the_players_hand() {
    let view = after(&[asked(501)], Instant::now());
    assert!(view.moves.client_moved.is_some());
}

#[test]
fn a_fights_uses_are_not_latched() {
    let fight = Message::ContextCreationEvent(game::ContextCreationEvent { context: 1 });
    let view = after(&[fight, asked(501), used_by(ME, 501), refused(501)], Instant::now());
    assert_eq!(view.uses, Uses::default());
    assert_eq!(view.moves.client_moved, None);
}

#[test]
fn an_end_before_its_use_or_after_its_first_end_is_not_its_own() {
    let view = after(&[ended(501), used_by(ME, 501)], Instant::now());
    assert_eq!(view.uses.ended, None, "an end before the use");
    let view = after(&[used_by(ME, 501), ended(501)], Instant::now());
    let first = view.uses.ended;
    let view = after(
        &[used_by(ME, 501), ended(501), used_by(ME + 1, 501), ended(501)],
        Instant::now(),
    );
    assert_eq!(
        view.uses.ended.map(|heard| heard.n),
        first.map(|heard| heard.n),
        "another actor's later use of the element"
    );
}

#[test]
fn an_end_in_a_fight_is_not_latched() {
    let fight = Message::ContextCreationEvent(game::ContextCreationEvent { context: 1 });
    let view = after(&[used_by(ME, 501), fight, ended(501)], Instant::now());
    assert!(view.uses.used.is_some());
    assert_eq!(view.uses.ended, None);
}
