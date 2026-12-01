//! The fights (`docs/fight.md`, ADRs 0024, 0030 and 0070): the state of a fight, which `game` fills from the
//! protocol's fight families (step 4's F6, `game/fight/`), then its rules (casting, moving, the line of sight), the AI
//! and the placement, which read it. The fight workstream owns this domain, `game/fight/`, the runtime's fight kinds and
//! the groups (`bot/group/`); a fight's acts follow the game's contract (`game::act`).

mod state;

pub(crate) use state::{
    Buff, BuffKind, Cast, Cooldown, Fight, Fighter, Kind, Mark, MarkKind, Moment, Points, Position, Refusal, Team,
};
