//! The marks on the ground (`docs/fight.md`): glyphs, traps, bombs' walls, portals and runes, from the server's mark
//! set until it takes the mark back. Meanings are the C# version's, measured on its captures (inferred, `main`'s
//! `fight_actions.proto`, 9f4 and D493), and replayed on the owner's (`replay.rs`): the server takes each mark back
//! itself, so the reading lets none go on its own.

use super::Reading;
use super::buffs::moment;
use crate::fight::{Mark, MarkKind};
use crate::game::around::on_the_map;
use crate::protocol::game::FightMark;

impl Reading {
    /// A mark set: one under an id the fight holds replaces it.
    pub(super) fn marked(&mut self, mark: &FightMark) {
        self.marks.retain(|(held, _)| held.id != mark.mark_id);
        let read = Mark {
            id: mark.mark_id,
            kind: match mark.r#type {
                0 => MarkKind::Glyph,
                1 => MarkKind::Trap,
                2 => MarkKind::Wall,
                3 => MarkKind::Portal,
                4 => MarkKind::Rune,
                other => MarkKind::Other(other),
            },
            author: mark.author_id,
            // Set by `view`, from the character's team.
            team: None,
            centre: on_the_map(mark.impact_cell),
            cells: mark.cells.iter().filter_map(|cell| on_the_map(cell.cell_id)).collect(),
            spell: mark.spell_id,
            casts: (mark.cast_spell_id != 0).then_some((mark.cast_spell_id, mark.grade)),
            ends: mark.end.and_then(moment),
        };
        self.marks.push((read, mark.team));
    }

    /// A mark the server took back.
    pub(super) fn unmarked(&mut self, id: i32) {
        self.marks.retain(|(held, _)| held.id != id);
    }
}
