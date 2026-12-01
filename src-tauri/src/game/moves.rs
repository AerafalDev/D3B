//! What the game said last of the character's walks and arrivals (`docs/game.md`, "Walks and arrivals"): each a latch
//! holding when it was heard, so that an act reads the outcome of its own request on any later view, and the order
//! of a batch read in one millisecond (lessons, "A walk's outcome is the server's last word").
//!
//! The game layer sees both sides' messages but never the bot's frames: a request is always the client's own. So the
//! client's walk, cancel and map change are the player's (or the client catching up), and its walk confirmation and
//! map information request are its echoes of what the server said (study `map-walk`; `main` D66, D69, D73).

use std::time::{Duration, Instant};

use super::around::on_the_map;
use super::path::timing::duration;
use crate::protocol::game::MapMovementEvent;

/// When a message was heard: its rank among the latches of its connection, which keeps a batch's order, and the time
/// its frame was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Heard {
    pub n: u64,
    pub at: Instant,
}

impl Heard {
    /// Whether it was heard after `other`, or `other` was never heard.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the walk and map change acts read it from step 4's G4")
    )]
    pub(crate) fn after(self, other: Option<Self>) -> bool {
        other.is_none_or(|other| self.n > other.n)
    }
}

/// The character's last walk the server showed (`MapMovementEvent` naming it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Shown {
    pub heard: Heard,
    /// Its first cell, where the character stood.
    pub from: i32,
    /// Its last cell, where the server has the character once it is over, refused or not confirmed (D85). A walk
    /// ending on this cell again is not followed by the client (D260): it lives as long as the selection.
    pub to: i32,
    /// How many steps it crosses.
    pub steps: usize,
    /// How long it takes the character to walk, as the client's step durations say (`game::path::timing`).
    pub walked: Duration,
    /// The map it was shown on.
    pub map: Option<i64>,
}

/// A walk the server refused (`MapMovementRefusedEvent`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Refusal {
    pub heard: Heard,
    /// The cell it names, where the server has the character: the next walk on the map starts there (verified, 776 of
    /// 776, 3.7.14.18).
    pub cell: Option<i32>,
}

/// What the game said last of the character's walks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Moves {
    pub shown: Option<Shown>,
    pub refused: Option<Refusal>,
    /// The server's answer to the walk's confirmation, `MapMovementConfirmResponse`: the walk is over.
    pub confirmed: Option<Heard>,
    /// The client's confirmation, `MapMovementConfirmRequest`, its echo of a walk shown (0.38 to 2.9 s after, D69).
    pub confirm_asked: Option<Heard>,
    /// The client's own walk, its cancel or its map change: the player's hand, or the client catching up.
    pub client_moved: Option<Heard>,
}

/// The map the server named last (`MapCurrentEvent`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Named {
    pub heard: Heard,
    pub map: i64,
}

/// What the game said last of the character's arrivals on a map.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Arrival {
    pub named: Option<Named>,
    /// The client's `MapInformationRequest`, its echo of a map named (0.6 to 1.3 s after, D73).
    pub asked: Option<Heard>,
    /// The map's information placing the character's actor: nothing is sent until the client drew it (D77).
    pub placed: Option<Heard>,
}

/// The walk `movement` shows, heard at `heard` on `map`, if it holds a cell of the map.
pub(super) fn shown(movement: &MapMovementEvent, heard: Heard, map: Option<i64>) -> Option<Shown> {
    let cells: Vec<u16> = movement
        .cells
        .iter()
        .filter_map(|cell| u16::try_from(*cell).ok())
        .collect();
    let from = movement.cells.first().copied().and_then(on_the_map)?;
    let to = movement.cells.last().copied().and_then(on_the_map)?;
    Some(Shown {
        heard,
        from,
        to,
        steps: movement.cells.len() - 1,
        walked: duration(&cells),
        map,
    })
}

/// The refusal naming the coordinates `x` and `y` (`MapMovementRefusedEvent`), heard at `heard`.
pub(super) fn refusal(x: i32, y: i32, heard: Heard) -> Refusal {
    Refusal {
        heard,
        cell: cell_at(x, y),
    }
}

/// The cell at the coordinates `x` and `y`: x is its column plus half its row rounded up, y its column less half its
/// row rounded down (`main:docs/client-game.md`, "The game, walked", all three refusals of 3.7.12.12), so the row is
/// x − y. `None` off the map.
pub(crate) fn cell_at(x: i32, y: i32) -> Option<i32> {
    let row = x.checked_sub(y)?;
    let column = y.checked_add(row.div_euclid(2))?;
    if !(0..14).contains(&column) {
        return None;
    }
    on_the_map(row.checked_mul(14)?.checked_add(column)?)
}

#[cfg(test)]
mod tests;
