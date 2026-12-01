//! The fight's casts and their refusals (`docs/fight.md`). Measured on the owner's captures of 3.7.14.18 (verified,
//! `replay.rs`): the server answers a cast asked, 28 ms after it, with the playing fighter's cast or with an error text,
//! or with nothing once the fight or the turn is over; a summon the character controls casts under its own id. The
//! spells' cooldowns are the server's, each refresh naming some spells of one fighter.

use super::Reading;
use crate::fight::{Cast, Cooldown, Refusal};
use crate::protocol::game::{
    FightCast, GameActionFightCastRequest, RefreshCooldownEvent, TextInformationEvent, fight_cast,
};

/// A text's kind as the schema numbers it: an error (inferred, the C# version: the kind of every refusal it measured).
const ERROR: i32 = 1;

impl Reading {
    /// A cast asked for the fighter playing: answered by a cast or an error text.
    pub(super) fn asked(&mut self, request: GameActionFightCastRequest) {
        self.asked = Some((request.spell_id, request.cell_id));
    }

    /// A cast announced: one asked is answered when its caster is the fighter playing.
    pub(super) fn cast(&mut self, cast: &FightCast, caster: i64) {
        let fight = self.fight();
        let turn = fight.turn;
        let playing = fight.playing;
        fight.casts.push(Cast {
            caster,
            spell: cast
                .kind
                .map(|fight_cast::Kind::Spell(spell)| (spell.spell_id, spell.level_id)),
            cell: cast.cell_id,
            target: (cast.target_id != 0).then_some(cast.target_id),
            critical: cast.critical == 1,
            turn,
        });
        if playing == Some(caster) {
            self.asked = None;
        }
    }

    /// An error text while a cast asked waits for its answer refuses it, when the fighter playing is the character
    /// (`me`) or a summon of its; any other text is not a cast's.
    pub(super) fn told(&mut self, text: &TextInformationEvent, me: Option<i64>) {
        if text.r#type != ERROR {
            return;
        }
        let Some((spell, cell)) = self.asked.take() else { return };
        let Some(caster) = self.fight().playing else { return };
        let mine = self
            .read_mut(caster)
            .is_some_and(|read| Some(caster) == me || (me.is_some() && read.fighter.summoner == me));
        if !mine {
            return;
        }
        let fight = self.fight();
        let turn = fight.turn;
        fight.refusals.push(Refusal {
            caster,
            spell,
            cell,
            text: text.text_id,
            turn,
        });
    }

    /// A fighter's cooldowns refreshed: each spell it names takes its new count, the last if named twice, and the
    /// others keep theirs. Replacing them all lost a spell's count when a Zobal's mask sent two refreshes of one spell
    /// each, which `main` paid with 166 refusals (D480, verified there).
    pub(super) fn cooled(&mut self, refresh: &RefreshCooldownEvent) {
        let Some(read) = self.read_mut(refresh.fighter_id) else {
            return;
        };
        let cooldowns = &mut read.fighter.cooldowns;
        for said in &refresh.cooldowns {
            match cooldowns.binary_search_by_key(&said.spell_id, |cooldown| cooldown.spell) {
                Ok(at) => cooldowns[at].rounds = said.rounds,
                Err(at) => cooldowns.insert(
                    at,
                    Cooldown {
                        spell: said.spell_id,
                        rounds: said.rounds,
                    },
                ),
            }
        }
    }
}
