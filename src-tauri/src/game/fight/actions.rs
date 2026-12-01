//! The fight's actions that move fighters, add them or take them out (`docs/fight.md`): a death, a slide (a push or a
//! pull), a teleport, a swap, a carry and its throw, and summons. Meanings are the C# version's, measured on its
//! captures (inferred, `main:src/D3B.Protocol/Game/fight_actions.proto`), and replayed on the owner's (`replay.rs`).

use super::{Read, Reading, SEEN};
use crate::fight::{Fighter, Kind, Position};
use crate::game::around::on_the_map;
use crate::protocol::game::{GameActionFightEvent, SummonedFighter, game_action_fight_event::Action};

impl Reading {
    /// Reads one action of the fight.
    pub(super) fn act(&mut self, event: &GameActionFightEvent) {
        let source = event.source_id;
        match &event.action {
            Some(Action::Death(death)) => {
                if let Some(read) = self.read_mut(death.target_id) {
                    read.fighter.alive = false;
                }
                self.carried
                    .retain(|&(carrier, carried)| carrier != death.target_id && carried != death.target_id);
            }
            Some(Action::Slide(slide)) => self.moved(slide.target_id, slide.to_cell),
            Some(Action::Teleport(teleport)) => self.moved(teleport.target_id, teleport.cell_id),
            Some(Action::Swap(swap)) => {
                let (from, to) = (self.position(source), self.position(swap.target_id));
                if let (Some(Position::Known(from)), Some(Position::Known(to))) = (from, to) {
                    self.moved(source, to);
                    self.moved(swap.target_id, from);
                }
            }
            // The carried fighter stands on its carrier's cell, and goes where it goes, until thrown.
            Some(Action::Carry(carry)) => {
                if let Some(Position::Known(cell)) = self.position(source) {
                    self.moved(carry.target_id, cell);
                }
                self.carried.push((source, carry.target_id));
            }
            Some(Action::Throw(thrown)) => {
                self.carried.retain(|&(_, carried)| carried != thrown.target_id);
                self.moved(thrown.target_id, thrown.cell_id);
            }
            Some(Action::Summons(summons)) => {
                let summoned = summons.fighters.as_ref().map(|fighters| fighters.summons.as_slice());
                for summon in summoned.unwrap_or_default() {
                    self.summoned(summon, source);
                }
            }
            None => {}
        }
    }

    /// A fighter moved onto `cell`, by an action: what it carries goes with it.
    pub(super) fn moved(&mut self, id: i64, cell: i32) {
        let Some(cell) = on_the_map(cell) else { return };
        if let Some(read) = self.read_mut(id) {
            read.fighter.position = Position::Known(cell);
        }
        let carried: Vec<i64> = (self.carried.iter())
            .filter(|&&(carrier, _)| carrier == id)
            .map(|&(_, carried)| carried)
            .collect();
        for carried in carried {
            if let Some(read) = self.read_mut(carried) {
                read.fighter.position = Position::Known(cell);
            }
        }
    }

    fn position(&self, id: i64) -> Option<Position> {
        (self.fighters.iter())
            .find(|read| read.fighter.id == id)
            .map(|read| read.fighter.position)
    }

    /// A fighter `summoner` summoned, on its team unless its spawn says another.
    fn summoned(&mut self, summon: &SummonedFighter, summoner: i64) {
        let monster = summon.entity.as_ref().and_then(|entity| entity.monster.as_ref());
        let stats = summon.stats.unwrap_or_default();
        let turn = self.fight.as_ref().map_or(0, |fight| fight.turn);
        for spawn in &summon.positions {
            let Some(actor) = &spawn.position else { continue };
            let cell = (actor.disposition.as_ref())
                .and_then(|disposition| disposition.cell_id)
                .and_then(on_the_map);
            let read = Read {
                fighter: Fighter {
                    id: actor.id,
                    kind: monster.map_or(Kind::Other, |monster| Kind::Monster {
                        monster: monster.monster_id,
                        grade: monster.grade.unwrap_or_default(),
                        level: 0,
                    }),
                    team: None,
                    position: match cell {
                        Some(cell) if stats.visibility == SEEN => Position::Known(cell),
                        _ => Position::UnknownSince { turn },
                    },
                    alive: spawn.alive,
                    summoner: Some(if stats.summoned { stats.summoner_id } else { summoner }),
                },
                team: spawn.team,
            };
            match self.read_mut(actor.id) {
                Some(known) => *known = read,
                None => self.fighters.push(read),
            }
        }
    }
}
