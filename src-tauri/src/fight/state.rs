//! The state of a fight as the fight workstream builds on it: its fighters, what each is, its team and where it is,
//! and whose turn it is. A position is one of three cases from the start, so that the AI never aims at a cell it only
//! remembers: an invisible enemy (an Sram, a monster) is unknown since a turn, or supposed where a spell or a sight
//! placed it (the 1.x kept the last cell known and aimed at nothing; the audit of 2026-11-30, § 7; A1 in
//! `docs/now/fight.md`).

/// Where a fighter is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Position {
    /// Its cell, as the server last said it.
    Known(i32),
    /// Not known since that turn: it turned invisible.
    UnknownSince { turn: u32 },
    /// Supposed on that cell since that turn, by what a spell or a sight showed.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "a revealing spell supposes a cell, read with the casts")
    )]
    Supposed { cell: i32, since: u32 },
}

/// Which side a fighter fights on, from the character's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Team {
    Mine,
    Theirs,
}

/// What a fighter is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A player's character: its breed's id and its level.
    Character { breed: i32, level: i32 },
    /// A monster, or a creature summoned: its id in the client's monster table, its grade and level (0 for a summon,
    /// whose summons give none).
    Monster { monster: i32, grade: i32, level: i32 },
    /// A companion its master's client plays.
    Companion { master: i64 },
    /// None of those the protocol declares.
    Other,
}

/// A fighter of the fight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Fighter {
    /// The game's id of the fighter: a character's own, negative for a monster or a summon.
    pub(crate) id: i64,
    pub(crate) kind: Kind,
    /// `None` while the character's own team is not known yet.
    pub(crate) team: Option<Team>,
    pub(crate) position: Position,
    pub(crate) alive: bool,
    /// Who summoned it, for a summon.
    pub(crate) summoner: Option<i64>,
    /// Its life and points, once its characteristics were read.
    pub(crate) points: Option<Points>,
    /// Its spells' cooldowns as the server last said them, sorted by spell: the server tells every side's, the
    /// enemies' included (verified on the owner's captures: 15,214 of 41,404 refreshes).
    pub(crate) cooldowns: Vec<Cooldown>,
    /// Its buffs, in the order given.
    pub(crate) buffs: Vec<Buff>,
}

impl Fighter {
    /// The states it is in: its buffs' of the state kind.
    #[cfg_attr(not(test), expect(dead_code, reason = "the AI reads it from step 6"))]
    pub(crate) fn states(&self) -> impl Iterator<Item = i32> {
        self.buffs
            .iter()
            .filter(|buff| buff.kind == BuffKind::State)
            .map(|buff| buff.parameter)
    }
}

/// A buff on a fighter, as the server gave it. Meanings are the C# version's (inferred, `main`'s
/// `fight_actions.proto`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Buff {
    /// Its id on its fighter, which a removal names.
    pub(crate) uid: i32,
    pub(crate) kind: BuffKind,
    /// Its action, by its effect's id: 950 a state, a characteristic's change otherwise.
    pub(crate) action: i32,
    /// The spell that gave it, its grade, and its effect's uid in the client's table.
    pub(crate) spell: i32,
    pub(crate) grade: i32,
    pub(crate) effect: i32,
    /// A characteristic's change, or the spell a modifier changes or a triggered buff casts.
    pub(crate) value: i32,
    /// A state's id, or a spell modifier's value.
    pub(crate) parameter: i32,
    /// Who gave it.
    pub(crate) source: i64,
    /// When it ends, as the server said it as it gave it; `None` for the whole fight. The server ends it then itself.
    pub(crate) ends: Option<Moment>,
}

/// What a buff is, by the schema's number (inferred, the C# version's measure of the effects giving each).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BuffKind {
    /// A characteristic changed, or a look, a shield, a control.
    Boost,
    State,
    SpellModifier,
    /// An effect waiting for its trigger.
    Triggered,
    /// A number never measured.
    Other(i32),
}

/// A moment of the fight: a round, and the turn in it by its fighter's place in the turns' order, from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Moment {
    pub(crate) round: u32,
    pub(crate) place: u32,
}

/// How many rounds a spell waits before it may be cast again, as the server counts them: 0 once it may, 63 not again
/// in the fight (inferred: 52 counts of the owner's captures, never lowered).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Cooldown {
    pub(crate) spell: i32,
    pub(crate) rounds: i32,
}

/// A fighter's life and points left. AP and MP may go below 0, as the server keeps them (`main`'s D470); `None`
/// until a characteristic said them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(
    clippy::struct_field_names,
    reason = "the game's words: action points, movement points"
)]
pub(crate) struct Points {
    pub(crate) life: i64,
    pub(crate) max_life: i64,
    pub(crate) action_points: Option<i64>,
    pub(crate) movement_points: Option<i64>,
}

/// A spell cast or a weapon's blow, as the server announced it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Cast {
    pub(crate) caster: i64,
    /// The spell and its level by its id in the client's table; `None` for a weapon's blow.
    pub(crate) spell: Option<(i32, i32)>,
    pub(crate) cell: i32,
    /// The fighter on the cell, when one stood there.
    pub(crate) target: Option<i64>,
    pub(crate) critical: bool,
    /// The round it was cast in.
    pub(crate) turn: u32,
}

/// A cast the server refused with an error text, instead of casting it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Refusal {
    /// The fighter whose turn it was: the character, or a summon it controls.
    pub(crate) caster: i64,
    /// The spell and cell asked; spell 0 for the weapon (inferred).
    pub(crate) spell: i32,
    pub(crate) cell: i32,
    /// The error text's id in the client's tables: 372 a weapon's blow in a state that prevents fighting (the C#
    /// version's D511, verified on the owner's captures: 51 of 58 refusals).
    pub(crate) text: i32,
    pub(crate) turn: u32,
}

/// A fight, as the protocol has told it so far.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Fight {
    /// The fight's number, which a join names; `None` before the server gives it.
    pub(crate) id: Option<i32>,
    /// Whether the placement is over and the turns have begun.
    pub(crate) started: bool,
    /// The round under way, from 1; 0 while the fighters are placed.
    pub(crate) turn: u32,
    /// The fighter whose turn it is, between its turn's start and end.
    pub(crate) playing: Option<i64>,
    pub(crate) fighters: Vec<Fighter>,
    /// Every cast of the fight, in order: what a spell's limits per turn and per target count.
    pub(crate) casts: Vec<Cast>,
    /// Every cast refused, in order.
    pub(crate) refusals: Vec<Refusal>,
    /// The marks on the ground, in the order set.
    pub(crate) marks: Vec<Mark>,
}

/// A mark on the ground, which casts its spell on a fighter in it as its turn begins or ends, or as it comes into it.
/// Meanings are the C# version's (inferred, `main`'s `fight_actions.proto`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Mark {
    /// Its id in the fight, which the server names it by as it strikes and goes.
    pub(crate) id: i32,
    pub(crate) kind: MarkKind,
    pub(crate) author: i64,
    /// Its author's side; `None` while the character's own team is not known yet.
    pub(crate) team: Option<Team>,
    /// The cell it was cast on, its zone's middle; `None` for a trap its enemies do not see.
    pub(crate) centre: Option<i32>,
    /// Its cells a fighter may stand on: none told for a trap its enemies do not see.
    pub(crate) cells: Vec<i32>,
    /// The spell that set it.
    pub(crate) spell: i32,
    /// The spell it casts and that spell's grade; `None` for a bombs' wall, which casts the wall's.
    pub(crate) casts: Option<(i32, i32)>,
    /// When it goes, as the server said it as it set it; `None` for one with no end. The server takes it back itself.
    pub(crate) ends: Option<Moment>,
}

/// What a mark is, by the schema's number (inferred, the C# version: the monsters' glyphs and traps, a Roublard's
/// walls, an Eliotrope's portals, a Huppermage's runes, D493).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MarkKind {
    Glyph,
    Trap,
    Wall,
    Portal,
    /// Set by a Huppermage's elemental spell; it strikes when its author triggers it.
    Rune,
    /// A number never measured.
    Other(i32),
}

impl Fight {
    /// The fighters of `team` alive and where they are known: those an AI may aim at without a spell that reveals.
    #[cfg_attr(not(test), expect(dead_code, reason = "the AI reads it from step 6"))]
    pub(crate) fn seen(&self, team: Team) -> impl Iterator<Item = (&Fighter, i32)> {
        self.fighters.iter().filter_map(move |fighter| match fighter.position {
            Position::Known(cell) if fighter.team == Some(team) && fighter.alive => Some((fighter, cell)),
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fighter(id: i64, team: Team, position: Position, alive: bool) -> Fighter {
        Fighter {
            id,
            kind: Kind::Other,
            team: Some(team),
            position,
            alive,
            summoner: None,
            points: None,
            cooldowns: Vec::new(),
            buffs: Vec::new(),
        }
    }

    #[test]
    fn only_the_living_known_fighters_are_seen() {
        let fight = Fight {
            turn: 3,
            fighters: vec![
                fighter(1, Team::Mine, Position::Known(100), true),
                fighter(-1, Team::Theirs, Position::Known(120), true),
                fighter(-2, Team::Theirs, Position::UnknownSince { turn: 2 }, true),
                fighter(-3, Team::Theirs, Position::Supposed { cell: 140, since: 3 }, true),
                fighter(-4, Team::Theirs, Position::Known(160), false),
            ],
            ..Fight::default()
        };
        let seen: Vec<_> = fight
            .seen(Team::Theirs)
            .map(|(fighter, cell)| (fighter.id, cell))
            .collect();
        assert_eq!(seen, [(-1, 120)], "never an invisible, a supposed or a dead one");
        assert_eq!(fight.seen(Team::Mine).count(), 1);
    }
}
