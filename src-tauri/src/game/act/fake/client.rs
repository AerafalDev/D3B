//! The fake game's messages, as the protocol decodes them, and its scripted client: the client confirms the walks
//! the server shows and asks what is on a map named, after the delays the tests choose (`main` D69 and D73 measured
//! 0.38 to 2.9 s and 0.6 to 1.3 s), or never. The server answers each 30 and 50 ms later, as measured (27 to 36 ms,
//! 29 to 101 ms).

use std::time::Duration;

use crate::game::View;
use crate::game::path::grid;
use crate::protocol::game::{
    self, Actor, ActorDisposition, Character, CharacterBasics, character_selection_event::Result as Selection,
    character_selection_event::Success,
};
use crate::protocol::{Message, Request};

/// The server's answer to the client's walk confirmation (27 to 36 ms, study `map-walk`).
pub(crate) const CONFIRM_ANSWER: Duration = Duration::from_millis(30);

/// The server's answer to the client's map information request (29 to 101 ms, `main` D73).
pub(crate) const INFORMATION_ANSWER: Duration = Duration::from_millis(50);

/// When the scripted client echoes what the server says: `None` never.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Echoes {
    /// After the character's walk is shown, its confirmation.
    pub confirm: Option<Duration>,
    /// After a map is named, its information request.
    pub information: Option<Duration>,
}

impl Default for Echoes {
    /// The client as it mostly is: a walk confirmed after 0.5 s, a map asked about after 0.7 s.
    fn default() -> Self {
        Self {
            confirm: Some(Duration::from_millis(500)),
            information: Some(Duration::from_millis(700)),
        }
    }
}

/// The selection of the character `me`.
pub(crate) fn chosen(me: i64) -> Message {
    Message::CharacterSelectionEvent(game::CharacterSelectionEvent {
        result: Some(Selection::Success(Success {
            character: Some(Character {
                id: me,
                basics: Some(CharacterBasics {
                    level: Some(50),
                    name: "Fake".into(),
                    look: None,
                }),
            }),
        })),
    })
}

/// The server naming `map`.
pub(crate) fn named(map: i64) -> Message {
    Message::MapCurrentEvent(game::MapCurrentEvent { map_id: map })
}

/// The map's information placing `me` on `cell` of `map`.
pub(crate) fn placed(map: i64, me: i64, cell: i32) -> Message {
    Message::MapInformationEvent(game::MapInformationEvent {
        actors: vec![Actor {
            id: me,
            disposition: Some(ActorDisposition {
                cell_id: Some(cell),
                direction: 1,
            }),
            information: None,
        }],
        map_id: map,
        ..Default::default()
    })
}

/// The walk of `me` along `cells`, shown.
pub(crate) fn shown(me: i64, cells: Vec<i32>) -> Message {
    Message::MapMovementEvent(game::MapMovementEvent { cells, actor_id: me })
}

/// The server refusing a walk, the character standing on `cell`.
pub(crate) fn refused(cell: i32) -> Message {
    let (row, column) = (cell / 14, cell % 14);
    Message::MapMovementRefusedEvent(game::MapMovementRefusedEvent {
        x: column + (row + 1) / 2,
        y: column - row / 2,
    })
}

/// The cells a walk request crosses, from its turning points (`direction << 12 | cell`, `game::path`), or `None`
/// when they do not lead from one to the next.
pub(crate) fn cells_of(request: &Request) -> Option<Vec<i32>> {
    let Request::MapMovementRequest(walk) = request else {
        return None;
    };
    let turns: Vec<(u16, u8)> = walk
        .key_movements
        .iter()
        .map(|key| Some((u16::try_from(key & 0xFFF).ok()?, u8::try_from(key >> 12).ok()?)))
        .collect::<Option<_>>()?;
    let (&(first, _), rest) = turns.split_first()?;
    if !grid::exists(first) {
        return None;
    }
    let mut cells = vec![first];
    for (index, &(to, _)) in rest.iter().enumerate() {
        let direction = turns[index].1;
        while cells.last() != Some(&to) {
            let next = grid::neighbour(*cells.last()?, direction)?;
            cells.push(next);
            if cells.len() > 560 {
                return None;
            }
        }
    }
    Some(cells.into_iter().map(i32::from).collect())
}

/// What the scripted client sends, and the server's answer, after `message` was heard on `view`: each with its delay.
/// A map's information places the character on `landing`, the cell the server's script lands it on.
pub(crate) fn echoes(echoes: Echoes, message: &Message, view: &View, landing: i32) -> Vec<(Duration, Message)> {
    let me = view.who.as_ref().map(|who| who.id);
    match message {
        Message::MapMovementEvent(walk) if Some(walk.actor_id) == me => echoes.confirm.map_or_else(Vec::new, |after| {
            vec![
                (
                    after,
                    Message::MapMovementConfirmRequest(game::MapMovementConfirmRequest::default()),
                ),
                (
                    after + CONFIRM_ANSWER,
                    Message::MapMovementConfirmResponse(game::MapMovementConfirmResponse {}),
                ),
            ]
        }),
        Message::MapCurrentEvent(current) => match (echoes.information, me) {
            (Some(after), Some(me)) => vec![
                (
                    after,
                    Message::MapInformationRequest(game::MapInformationRequest { map_id: current.map_id }),
                ),
                (after + INFORMATION_ANSWER, placed(current.map_id, me, landing)),
            ],
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}
