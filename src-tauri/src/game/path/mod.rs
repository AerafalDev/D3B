//! The paths: how the character walks on a map and goes from map to map, pure functions of the game data and of
//! where it stands, with no I/O (`docs/play.md`, ADR 0021). The acts send what they give.

pub(super) mod cell_path;
pub(super) mod criterion;
pub(super) mod exits;
pub(super) mod grid;
pub(super) mod ground;
pub(super) mod timing;
pub(super) mod walks;
mod world_path;

#[cfg(test)]
mod tests;
