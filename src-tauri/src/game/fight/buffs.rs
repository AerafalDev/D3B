//! The fighters' buffs and states (`docs/fight.md`): each buff as the server gives it, until the server ends or
//! removes it. Meanings are the C# version's (inferred, `main`'s `fight_actions.proto`). Replayed on the owner's
//! captures of 3.7.14.18 (verified, `replay.rs`): the server ends every buff itself, its time over as a turn begins,
//! its fighter dead or thrown, so the reading lets none go on its own, unlike `main` (D191, D193), which let them go
//! before the server's word.

use super::Reading;
use crate::fight::{Buff, BuffKind, Moment};
use crate::protocol::game::{FightBuffGiven, FightBuffsRemoval, FightMoment};

impl Reading {
    /// A buff given: one under a uid its fighter holds replaces it.
    pub(super) fn buffed(&mut self, given: &FightBuffGiven) {
        let Some(buff) = &given.buff else { return };
        let Some(read) = self.read_mut(buff.target_id) else {
            return;
        };
        let buffs = &mut read.fighter.buffs;
        buffs.retain(|held| held.uid != buff.uid);
        buffs.push(Buff {
            uid: buff.uid,
            kind: match buff.kind {
                0 => BuffKind::Boost,
                2 => BuffKind::State,
                4 => BuffKind::SpellModifier,
                7 => BuffKind::Triggered,
                other => BuffKind::Other(other),
            },
            action: given.action_id,
            spell: buff.spell_id,
            grade: buff.grade,
            effect: buff.effect_uid,
            value: buff.value,
            parameter: buff.parameter,
            source: given.source_id,
            ends: buff.end.and_then(moment),
        });
    }

    /// A buff of `target` the server ended or removed, by its uid.
    pub(super) fn unbuffed(&mut self, target: i64, uid: i32) {
        if let Some(read) = self.read_mut(target) {
            read.fighter.buffs.retain(|buff| buff.uid != uid);
        }
    }

    /// A spell's buffs removed from its target. A dispel names no spell: the server then ends each buff it takes, those
    /// that cannot be dispelled kept (`main`'s D486).
    pub(super) fn dispelled(&mut self, removal: &FightBuffsRemoval) {
        if removal.spell_id == 0 {
            return;
        }
        if let Some(read) = self.read_mut(removal.target_id) {
            read.fighter.buffs.retain(|buff| buff.spell != removal.spell_id);
        }
    }
}

/// When a buff or a mark ends: `None` for one of the whole fight, its round -1.
pub(super) fn moment(end: FightMoment) -> Option<Moment> {
    Some(Moment {
        round: u32::try_from(end.round).ok()?,
        place: u32::try_from(end.turn).unwrap_or_default(),
    })
}
