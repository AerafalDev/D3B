//! What the server said last in one of the client's texts (`docs/game.md`, "Texts"; step 4's F5): a latch of the same
//! ranks as the walks' (`game::latch::moves`), so that an act reads the server's word on its own request on any later
//! view, a teleport refused (`main` D84: one of the error kind 28 ms after the request, and nothing else), a zaap's
//! cost, a bank's take refused. Fights read their own texts (`game/fight/`).

use super::moves::Heard;
use crate::protocol::game::TextInformationEvent;

/// A text the server sent (`TextInformationEvent`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Text {
    pub heard: Heard,
    /// The text's id in the client's tables: 474 a teleport refused during a dialog or a walk, 416 one from a map no
    /// one teleports from (`main` D84, D248).
    pub id: i32,
    /// Its kind, read as its number: 0 an information, 1 an error (inferred, the C# version).
    pub kind: i32,
    /// What its numbered placeholders become.
    pub parameters: Vec<String>,
}

/// An alteration of the character, as `AlterationsSnapshotEvent` lists it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Alteration {
    /// Its id in the game data.
    pub id: i64,
    /// What is left of it.
    pub remaining: i64,
}

/// The kind of a text that refuses something.
pub(crate) const ERROR: i32 = 1;

impl Text {
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the zaap and storage acts read it from step 4's R8")
    )]
    pub(crate) fn is_error(&self) -> bool {
        self.kind == ERROR
    }
}

/// The text `text` says, heard at `heard`.
pub(in crate::game) fn text(text: &TextInformationEvent, heard: Heard) -> Text {
    Text {
        heard,
        id: text.text_id,
        kind: text.r#type,
        parameters: text.parameters.clone(),
    }
}

#[cfg(test)]
mod tests;
