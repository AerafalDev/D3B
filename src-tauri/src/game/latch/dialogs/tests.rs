use std::time::Instant;

use crate::game::{Character, View};
use crate::protocol::Message;
use crate::protocol::game;

const BANKER: i32 = -20_001;

fn chosen() -> Message {
    Message::CharacterSelectionEvent(game::CharacterSelectionEvent {
        result: Some(game::character_selection_event::Result::Success(
            game::character_selection_event::Success {
                character: Some(game::Character { id: 1, basics: None }),
            },
        )),
    })
}

fn talks() -> Message {
    Message::NpcActionRequest(game::NpcActionRequest {
        action: 3,
        map_id: 1,
        npc_actor_id: BANKER,
    })
}

fn opened() -> Message {
    Message::NpcDialogCreationEvent(game::NpcDialogCreationEvent {
        map_id: 1,
        npc_actor_id: BANKER,
    })
}

fn asks(message: i32, replies: &[i32]) -> Message {
    Message::NpcDialogQuestionEvent(game::NpcDialogQuestionEvent {
        replies: replies.iter().map(|&reply_id| game::NpcReply { reply_id }).collect(),
        message_id: message,
    })
}

fn replies(reply: i32) -> Message {
    Message::NpcDialogReplyRequest(game::NpcDialogReplyRequest { reply_id: reply })
}

fn left(kind: i32) -> Message {
    Message::DialogLeaveEvent(game::DialogLeaveEvent { r#type: kind })
}

fn leaves() -> Message {
    Message::DialogLeaveRequest(game::DialogLeaveRequest { r#type: 1 })
}

/// The character chosen, then fed `messages` in one batch.
fn after(messages: &[Message]) -> View {
    let now = Instant::now();
    let mut character = Character::default();
    for message in std::iter::once(&chosen()).chain(messages) {
        character.apply(message, now, 0);
    }
    character.view(now, 0)
}

#[test]
fn a_dialog_opens_asks_and_closes_in_order() {
    let view = after(&[opened(), asks(318, &[259, 3_007])]);
    assert!(view.dialogs.open());
    let start = view.dialogs.opened.unwrap_or_else(|| panic!("opened"));
    assert_eq!(start.npc, BANKER);
    let question = view.dialogs.question.clone().unwrap_or_else(|| panic!("asked"));
    assert_eq!((question.message, question.replies), (318, vec![259, 3_007]));
    assert!(question.heard.after(Some(start.heard)));

    let view = after(&[opened(), asks(318, &[259]), left(1)]);
    assert!(!view.dialogs.open());
    assert_eq!(view.dialogs.left.map(|left| left.kind), Some(1));
}

#[test]
fn a_question_may_offer_no_reply() {
    let view = after(&[opened(), asks(400, &[])]);
    assert_eq!(view.dialogs.question.map(|question| question.replies), Some(Vec::new()));
}

#[test]
fn an_action_refused_is_latched() {
    let view = after(&[talks(), Message::NpcActionErrorEvent(game::NpcActionErrorEvent {})]);
    assert!(view.dialogs.refused.is_some());
    assert!(!view.dialogs.open());
}

#[test]
fn the_clients_talk_and_reply_are_the_players_hand() {
    assert!(after(&[talks()]).moves.client_moved.is_some());
    assert!(after(&[opened(), replies(259)]).moves.client_moved.is_some());
}

#[test]
fn a_leave_is_the_players_in_a_dialog_and_the_clients_own_after_it() {
    let inside = after(&[opened(), leaves()]);
    assert!(inside.moves.client_moved.is_some(), "the player closes the dialog");
    // `main` D81: the client's two requests after the server ended the bank are its own.
    let outside = after(&[opened(), left(11), leaves(), leaves()]);
    assert_eq!(outside.moves.client_moved, None);
    assert_eq!(after(&[leaves()]).moves.client_moved, None, "no dialog open");
}

#[test]
fn a_new_dialog_reopens_after_one_over() {
    let view = after(&[opened(), left(1), opened()]);
    assert!(view.dialogs.open());
}

#[test]
fn a_new_selection_forgets_the_dialogs() {
    let view = after(&[opened(), asks(318, &[259]), chosen()]);
    assert_eq!(view.dialogs, crate::game::latch::dialogs::Dialogs::default());
}

fn bank_opened() -> Message {
    Message::ExchangeStartedWithStorageEvent(game::ExchangeStartedWithStorageEvent { r#type: 15 })
}

fn bank_left() -> Message {
    Message::ExchangeLeaveEvent(game::ExchangeLeaveEvent { r#type: 11 })
}

#[test]
fn the_banks_exchange_opens_as_the_bankers_dialog_ends() {
    let view = after(&[opened(), asks(318, &[259]), replies(259), left(1), bank_opened()]);
    assert!(!view.dialogs.open());
    assert!(view.dialogs.exchanging());
    assert_eq!(view.dialogs.exchange.map(|exchange| exchange.kind), Some(15));
    let view = after(&[bank_opened(), bank_left()]);
    assert!(!view.dialogs.exchanging());
}

#[test]
fn a_leave_while_the_bank_is_open_is_the_players_and_after_it_the_clients_own() {
    let view = after(&[left(1), bank_opened(), leaves()]);
    assert!(view.moves.client_moved.is_some(), "the player closes the bank");
    let view = after(&[left(1), bank_opened(), bank_left(), leaves(), leaves()]);
    assert_eq!(
        view.moves.client_moved, None,
        "the client's two after the bank ended (`main` D81)"
    );
}

#[test]
fn a_guild_chest_and_another_characters_exchange_open_too() {
    let chest =
        Message::ExchangeStartedWithTabbedStorageEvent(game::ExchangeStartedWithTabbedStorageEvent { r#type: 21 });
    assert!(after(&[chest]).dialogs.exchanging());
    let trade = Message::ExchangeStartedWithPlayerEvent(game::ExchangeStartedWithPlayerEvent { r#type: 1 });
    assert_eq!(after(&[trade]).dialogs.exchange.map(|exchange| exchange.kind), Some(1));
}

#[test]
fn a_fight_or_a_new_map_ends_what_was_open() {
    let fight = Message::ContextCreationEvent(game::ContextCreationEvent { context: 1 });
    let view = after(&[opened(), bank_opened(), fight, leaves()]);
    assert!(!view.dialogs.open() && !view.dialogs.exchanging());
    assert_eq!(
        view.moves.client_moved, None,
        "a leave in the fight is not the player's"
    );
    let elsewhere = Message::MapCurrentEvent(game::MapCurrentEvent { map_id: 99 });
    let view = after(&[opened(), elsewhere, leaves()]);
    assert!(!view.dialogs.open());
    assert_eq!(view.moves.client_moved, None);
}
