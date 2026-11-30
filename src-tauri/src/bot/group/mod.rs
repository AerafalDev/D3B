//! The groups (the fight workstream, ADR 0030): the explicit state machine of a group's entry into a fight, each
//! transition on what the server says (the fights open, the members, the placement, ready) with a bounded deadline and
//! a typed outcome (ADR 0022), the master ready only on each follower's observed state; then following, joining,
//! the group's bank and keys. The group's acts (invite, accept, follow) are the game's (`game::act`). Empty until its
//! first PR.
