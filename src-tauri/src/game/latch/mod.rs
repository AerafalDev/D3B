//! What the game said last of the character's walks, arrivals, uses and dialogs: latches of one rank per connection,
//! so that an act reads the outcome of its own request on any later view, and a batch read in one millisecond keeps
//! its order (`docs/game.md`, "Walks and arrivals", "Uses", "Dialogs and exchanges").

pub(crate) mod dialogs;
pub(crate) mod moves;
pub(crate) mod texts;
pub(crate) mod uses;
