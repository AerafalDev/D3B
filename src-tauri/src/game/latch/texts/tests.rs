use std::time::Instant;

use super::*;
use crate::game::{Character, View};
use crate::protocol::Message;
use crate::protocol::game;

fn chosen() -> Message {
    Message::CharacterSelectionEvent(game::CharacterSelectionEvent {
        result: Some(game::character_selection_event::Result::Success(
            game::character_selection_event::Success {
                character: Some(game::Character { id: 1, basics: None }),
            },
        )),
    })
}

fn said(id: i32, kind: i32) -> Message {
    Message::TextInformationEvent(game::TextInformationEvent {
        text_id: id,
        r#type: kind,
        parameters: vec!["120".into()],
    })
}

fn snapshot(alterations: &[(i64, i64)]) -> Message {
    Message::AlterationsSnapshotEvent(game::AlterationsSnapshotEvent {
        alterations: alterations
            .iter()
            .map(|&(alteration_id, remaining)| game::RoleplayAlteration {
                alteration_id,
                remaining,
            })
            .collect(),
    })
}

fn after(messages: &[Message]) -> View {
    let now = Instant::now();
    let mut character = Character::default();
    for message in std::iter::once(&chosen()).chain(messages) {
        character.apply(message, now, 0);
    }
    character.view(now, 0)
}

#[test]
fn the_last_text_is_latched_with_its_id_kind_and_parameters() {
    let view = after(&[said(46, 0), said(474, ERROR)]);
    let text = view.text.unwrap_or_else(|| panic!("said"));
    assert_eq!(
        (text.id, text.kind, text.parameters),
        (474, ERROR, vec!["120".to_owned()])
    );
}

#[test]
fn an_error_is_told_from_an_information() {
    let error = after(&[said(474, ERROR)]).text.unwrap_or_else(|| panic!("said"));
    assert!(error.is_error());
    let information = after(&[said(46, 0)]).text.unwrap_or_else(|| panic!("said"));
    assert!(!information.is_error());
}

#[test]
fn a_text_after_a_request_ranks_after_it() {
    let walk = Message::MapMovementRequest(game::MapMovementRequest::default());
    let view = after(&[walk, said(474, ERROR)]);
    let text = view.text.unwrap_or_else(|| panic!("said"));
    assert!(text.heard.after(view.moves.client_moved));
}

#[test]
fn a_snapshot_gives_the_alterations_whole() {
    let view = after(&[snapshot(&[(10, 3), (11, 0)]), snapshot(&[(12, 1)])]);
    assert_eq!(view.alterations, Some(vec![Alteration { id: 12, remaining: 1 }]));
    assert_eq!(after(&[]).alterations, None, "none known before a snapshot");
}

#[test]
fn a_new_selection_forgets_the_text_and_the_alterations() {
    let view = after(&[said(46, 0), snapshot(&[(10, 3)]), chosen()]);
    assert_eq!((view.text, view.alterations), (None, None));
}

#[test]
fn a_fights_texts_are_not_latched() {
    let fight = Message::ContextCreationEvent(game::ContextCreationEvent { context: 1 });
    assert_eq!(after(&[fight, said(372, ERROR)]).text, None);
}

#[test]
fn the_last_text_counts_in_the_last_rank() {
    let view = after(&[
        Message::MapMovementRequest(game::MapMovementRequest::default()),
        said(474, ERROR),
    ]);
    let text = view.text.as_ref().map(|text| text.heard.n);
    assert_eq!(Some(crate::game::act::reflexes::last_rank(&view)), text);
}
