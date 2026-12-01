//! The fight's reading (step 4's F6, the fight workstream; `docs/fight.md`): the fight's frame read from the protocol
//! into the fight domain's state (`crate::fight`), which the character's view carries. Who fights, what each fighter
//! is, its team and its cell, who died, the round and whose turn it is; the actions that move fighters, add them or
//! take them out (`actions.rs`), each fighter's life, AP and MP (`points.rs`), the casts, their refusals and the
//! spells' cooldowns (`casts.rs`), the buffs and states (`buffs.rs`), and the marks on the ground (`marks.rs`).
//! Meanings are the C# version's, measured on its captures (inferred, `main:src/D3B.Protocol/Game/fights.proto`), and
//! replayed on the owner's (`replay.rs`).

mod actions;
mod buffs;
mod casts;
mod marks;
mod points;

use super::around::on_the_map;
use crate::fight::{Fight, Fighter, Kind, Mark, Position, Team};
use crate::protocol::Message;
use crate::protocol::game::{FightActor, context_creation_event::GameContext, fight_fighter};

/// A fighter's visibility when it is seen: the value of every fighter of the C# version's captures (verified there,
/// no fighter invisible); any other is read as not seen (inferred).
const SEEN: i32 = 2;

/// A fighter as read, its team by the protocol's number: whose side it is on depends on the character's team, which
/// may come after it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Read {
    fighter: Fighter,
    team: i32,
    raw: points::Raw,
}

/// The fight under way, read from each decoded message of the connection.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Reading {
    fight: Option<Fight>,
    fighters: Vec<Read>,
    /// The character's team by the protocol's number, from the placement or from its own fighter.
    my_team: Option<i32>,
    /// Each carrier and the fighter it carries, which stands on its cell.
    carried: Vec<(i64, i64)>,
    /// The spell and cell of a cast asked, until the server answers it.
    asked: Option<(i32, i32)>,
    /// The marks on the ground, each with its author's team by the protocol's number.
    marks: Vec<(Mark, i32)>,
}

impl Reading {
    /// Reads `message`; `me` is the character's id when it was chosen.
    pub(crate) fn apply(&mut self, message: &Message, me: Option<i64>) {
        match message {
            Message::ContextCreationEvent(created) => {
                *self = Self::default();
                if GameContext::try_from(created.context) == Ok(GameContext::Fight) {
                    self.fight = Some(Fight::default());
                }
            }
            _ if self.fight.is_none() => {}
            Message::FightStartingEvent(starting) => self.fight().id = Some(starting.fight_id),
            Message::FightPlacementPossiblePositionsEvent(placement) => self.my_team = Some(placement.team),
            Message::FightFighterShowEvent(shown) => {
                if let Some(actor) = &shown.fighter {
                    self.show(actor, me);
                }
            }
            // Every fighter: those it leaves out are no longer in the fight.
            Message::FightSynchronizeEvent(synchronized) => {
                for actor in &synchronized.fighters {
                    self.show(actor, me);
                }
                self.fighters
                    .retain(|read| synchronized.fighters.iter().any(|actor| actor.id == read.fighter.id));
            }
            Message::EntitiesDispositionEvent(disposition) => {
                for each in &disposition.dispositions {
                    if let (Some(id), Some(cell)) = (each.entity_id, each.cell_id.and_then(on_the_map)) {
                        self.place(id, cell);
                    }
                }
            }
            // A walk lists every cell it crosses, from where the walker stood: it stops on the last.
            Message::MapMovementEvent(walk) => {
                if let Some(&cell) = walk.cells.last() {
                    self.moved(walk.actor_id, cell);
                }
            }
            Message::GameActionFightEvent(action) => self.act(action),
            Message::GameActionFightCastRequest(request) => self.asked(*request),
            Message::TextInformationEvent(text) => self.told(text, me),
            Message::RefreshCooldownEvent(refresh) => self.cooled(refresh),
            Message::FightEffectsEvent(effects) => {
                if let Some(given) = &effects.given {
                    self.buffed(given);
                }
            }
            Message::FightBuffEndEvent(ended) => self.unbuffed(ended.target_id, ended.uid),
            Message::FightRefreshCharacterStatsEvent(refresh) => {
                if let (Some(read), Some(stats)) = (self.read_mut(refresh.fighter_id), &refresh.stats) {
                    read.raw.refreshed(&stats.characteristics);
                }
            }
            Message::FightTurnListEvent(list) => {
                for entry in list.entries.iter().filter_map(|entry| entry.fighter.as_ref()) {
                    if let Some(read) = self.read_mut(entry.fighter_id) {
                        read.fighter.alive = !entry.dead;
                    }
                }
            }
            Message::FightStartEvent(_) => self.fight().started = true,
            Message::FightNewRoundEvent(round) => self.fight().turn = turn(round.round),
            Message::FightTurnEvent(started) => {
                self.asked = None;
                let fight = self.fight();
                fight.started = true;
                fight.turn = turn(started.round);
                fight.playing = Some(started.fighter_id);
            }
            Message::FightTurnEndEvent(ended) => {
                self.asked = None;
                let fight = self.fight();
                if fight.playing == Some(ended.fighter_id) {
                    fight.playing = None;
                }
            }
            _ => {}
        }
    }

    /// The fight under way, its fighters' teams from the character's (`None` until it is known); `None` out of a
    /// fight.
    pub(crate) fn view(&self) -> Option<Fight> {
        let mut fight = self.fight.clone()?;
        fight.fighters = self
            .fighters
            .iter()
            .map(|read| Fighter {
                team: self
                    .my_team
                    .map(|mine| if read.team == mine { Team::Mine } else { Team::Theirs }),
                points: read.raw.points(),
                ..read.fighter.clone()
            })
            .collect();
        fight.marks = (self.marks.iter())
            .map(|(mark, team)| Mark {
                team: self
                    .my_team
                    .map(|mine| if *team == mine { Team::Mine } else { Team::Theirs }),
                ..mark.clone()
            })
            .collect();
        Some(fight)
    }

    /// The fight under way: only called once a fight's context made one.
    fn fight(&mut self) -> &mut Fight {
        self.fight.get_or_insert_default()
    }

    fn read_mut(&mut self, id: i64) -> Option<&mut Read> {
        self.fighters.iter_mut().find(|read| read.fighter.id == id)
    }

    /// A fighter shown or synchronized, replacing what was read of it.
    fn show(&mut self, actor: &FightActor, me: Option<i64>) {
        let Some(fighter) = actor
            .information
            .as_ref()
            .and_then(|information| information.fighter.as_ref())
        else {
            return;
        };
        let turn = self.fight.as_ref().map_or(0, |fight| fight.turn);
        let stats = fighter.stats.clone().unwrap_or_default();
        let spawn = fighter.spawn.unwrap_or_default();
        let cell = actor
            .disposition
            .as_ref()
            .and_then(|disposition| disposition.cell_id)
            .and_then(on_the_map);
        // A fighter still unseen keeps the round it turned so (ADR 0030).
        let unseen_since = match self.read_mut(actor.id).map(|known| known.fighter.position) {
            Some(Position::UnknownSince { turn: since }) => since,
            _ => turn,
        };
        let position = match cell {
            Some(cell) if stats.visibility == SEEN => Position::Known(cell),
            _ => Position::UnknownSince { turn: unseen_since },
        };
        if Some(actor.id) == me {
            self.my_team = Some(spawn.team);
        }
        let read = Read {
            fighter: Fighter {
                id: actor.id,
                kind: kind(fighter.kind.as_ref()),
                // Set by `view`, from the character's team.
                team: None,
                position,
                alive: spawn.alive,
                summoner: stats.summoned.then_some(stats.summoner_id),
                points: None,
                cooldowns: Vec::new(),
                buffs: Vec::new(),
            },
            team: spawn.team,
            raw: points::Raw::shown(&stats.characteristics),
        };
        match self.read_mut(actor.id) {
            // Shown again, it keeps what only the actions and the refreshes told of it.
            Some(known) => {
                let mut raw = known.raw;
                raw.shown_again(&stats.characteristics);
                let cooldowns = std::mem::take(&mut known.fighter.cooldowns);
                let buffs = std::mem::take(&mut known.fighter.buffs);
                *known = Read {
                    raw,
                    fighter: Fighter {
                        cooldowns,
                        buffs,
                        ..read.fighter
                    },
                    ..read
                };
            }
            None => self.fighters.push(read),
        }
    }

    /// A fighter seen on `cell`.
    fn place(&mut self, id: i64, cell: i32) {
        if let Some(read) = self.read_mut(id) {
            read.fighter.position = Position::Known(cell);
        }
    }
}

/// A round's number as the state counts it: a negative one, never seen, as 0.
fn turn(round: i32) -> u32 {
    u32::try_from(round).unwrap_or_default()
}

fn kind(kind: Option<&fight_fighter::Kind>) -> Kind {
    match kind {
        Some(fight_fighter::Kind::Named(named)) => named.character.map_or(Kind::Other, |character| Kind::Character {
            breed: character.breed_id,
            level: character.level,
        }),
        Some(fight_fighter::Kind::Ai(ai)) => ai.monster.map_or(Kind::Other, |monster| Kind::Monster {
            monster: monster.monster_id,
            grade: monster.grade,
            level: monster.level,
        }),
        Some(fight_fighter::Kind::Companion(companion)) => Kind::Companion {
            master: companion.master_id,
        },
        None => Kind::Other,
    }
}

#[cfg(test)]
mod replay;
#[cfg(test)]
mod tests;
