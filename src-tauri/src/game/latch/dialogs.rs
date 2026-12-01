//! What the game said last of the character's dialogs with NPCs (`docs/game.md`, "Dialogs"; step 4's F5): each a latch
//! of the same ranks as the walks' (`game::latch::moves`), so that the dialog act (step 4's R8) reads the outcome of its own
//! request on any later view. The client's own action on an NPC and its reply are the player's hand; its request to
//! leave is the player's while a dialog is open, and the client's own once the server ended it (`main` D81: the client
//! sends two of them 1 to 178 ms after the bank closed). So a request to leave is the player's while a dialog or an
//! exchange is open: the bank's window is an exchange, opened as the banker's dialog ends.

use super::moves::Heard;
use crate::protocol::game::NpcDialogQuestionEvent;

/// A dialog with an NPC opened (`NpcDialogCreationEvent`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Opened {
    pub heard: Heard,
    /// The NPC's actor id on the map, negative.
    pub npc: i32,
}

/// What the NPC said last (`NpcDialogQuestionEvent`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Question {
    pub heard: Heard,
    /// The question's id in the game data.
    pub message: i32,
    /// The replies the character may give, by their ids in the game data; none for some questions.
    pub replies: Vec<i32>,
}

/// A dialog over (`DialogLeaveEvent`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Left {
    pub heard: Heard,
    /// What kind: an NPC's 1, a zaap's 10, the bank's exchange 11, in the C# version's captures.
    pub kind: i32,
}

/// What the game said last of the character's dialogs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Dialogs {
    pub opened: Option<Opened>,
    pub question: Option<Question>,
    /// An action on an NPC the server refused (`NpcActionErrorEvent`): an NPC the map lacks, or one already in a dialog.
    pub refused: Option<Heard>,
    pub left: Option<Left>,
    /// An exchange opened (`ExchangeStarted*Event`): the bank's storage after the banker's reply, the guild's chest's,
    /// another character's.
    pub exchange: Option<Exchange>,
    /// An exchange over (`ExchangeLeaveEvent`).
    pub exchange_left: Option<Left>,
}

/// An exchange opened: its kind, 15 the bank's, 21 the guild's chest's, 1 another character's, in the C# version's
/// captures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Exchange {
    pub heard: Heard,
    pub kind: i32,
}

impl Dialogs {
    /// Whether a dialog with an NPC is open: one opened after the last one over.
    pub(crate) fn open(&self) -> bool {
        self.opened
            .is_some_and(|opened| opened.heard.after(self.left.map(|left| left.heard)))
    }

    /// Ends what is open, the server having started a fight or named a new map: a dialog or an exchange does not
    /// outlive them (inferred), so the client's later requests to leave are its own.
    pub(in crate::game) fn close(&mut self) {
        self.opened = None;
        self.exchange = None;
    }

    /// Whether an exchange is open: one opened after the last one over.
    pub(crate) fn exchanging(&self) -> bool {
        self.exchange
            .is_some_and(|exchange| exchange.heard.after(self.exchange_left.map(|left| left.heard)))
    }
}

/// The question `asked` says, heard at `heard`.
pub(in crate::game) fn question(asked: &NpcDialogQuestionEvent, heard: Heard) -> Question {
    Question {
        heard,
        message: asked.message_id,
        replies: asked.replies.iter().map(|reply| reply.reply_id).collect(),
    }
}

#[cfg(test)]
mod tests;
