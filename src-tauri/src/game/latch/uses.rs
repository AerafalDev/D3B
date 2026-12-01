//! What the game said last of the character's uses of an element (`docs/game.md`, "Uses"; step 4's F5): each a latch
//! of the same ranks as the walks' (`game::latch::moves`), so that the use act (step 4's R5) reads the outcome of its own
//! request on any later view. The server tells every actor of the map when one starts using an element and when its
//! use ends; it refuses the character's own use to it alone (`main` D75, measured on 3.7.12.12 and the owner's captures
//! of 3.7.14.18). The client's own use request is the player's hand, latched with its walks (`Moves::client_moved`).

use std::time::Duration;

use super::moves::Heard;
use crate::protocol::game::InteractiveUsedEvent;

/// The character's last use the server started (`InteractiveUsedEvent` naming it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Used {
    pub heard: Heard,
    pub element: i32,
    /// The skill's id in the game data's skills.
    pub skill: i32,
    /// How long the use lasts, as the server says it.
    pub lasts: Duration,
}

/// A use the server refused the character (`InteractiveUseErrorEvent`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UseRefusal {
    pub heard: Heard,
    pub element: i32,
}

/// What the game said last of the character's uses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Uses {
    pub used: Option<Used>,
    pub refused: Option<UseRefusal>,
    /// The end of the last use started (`InteractiveUseEndedEvent` naming its element after it).
    pub ended: Option<Heard>,
}

/// The use `used` starts, heard at `heard`: its duration in tenths of a second.
pub(in crate::game) fn used(used: &InteractiveUsedEvent, heard: Heard) -> Used {
    Used {
        heard,
        element: used.element_id,
        skill: used.skill_id,
        lasts: Duration::from_millis(u64::try_from(used.duration).unwrap_or(0) * 100),
    }
}

/// The refusal of the use of `element` (`InteractiveUseErrorEvent`), heard at `heard`.
pub(in crate::game) fn refusal(element: i32, heard: Heard) -> UseRefusal {
    UseRefusal { heard, element }
}

#[cfg(test)]
mod tests;
