//! The fights (`docs/fight.md`, ADRs 0024, 0030 and 0070): the state of a fight, which `game` fills from the
//! protocol's fight families (step 4's F6), then its rules (casting, moving, the line of sight), the AI and the
//! placement, which read it. The fight workstream owns this domain, `game/fight/`, the runtime's fight kinds and the
//! groups (`bot/group/`); a fight's acts follow the game's contract (`game::act`).

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the fight's reading fills it from step 4's F6, and the AI reads it from step 6"
    )
)]
mod state;
