//! The fight's actions that move fighters, add them or take them out (`docs/fight.md`): a death, a slide (a push or a
//! pull), a teleport, a swap, a carry and its throw, and summons. Meanings are the C# version's, measured on its
//! captures (inferred, `main:src/D3B.Protocol/Game/fight_actions.proto`), and replayed on the owner's (`replay.rs`).

use super::{Read, Reading, SEEN};
use crate::fight::{Fighter, Kind, Position};
use crate::game::around::on_the_map;
use crate::protocol::game::{
    GameActionFightEvent, SummonedFighter, fight_buff_removal, game_action_fight_event::Action,
};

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
            Some(Action::Throw(thrown)) => self.moved(thrown.target_id, thrown.cell_id),
            Some(Action::BuffsRemoval(removal)) => self.dispelled(removal),
            Some(Action::MarkSet(set)) => {
                if let Some(mark) = &set.mark {
                    self.marked(mark);
                }
            }
            Some(Action::MarkRemoved(removed)) => self.unmarked(removed.mark_id),
            Some(Action::BuffRemoval(removal)) => {
                if let Some(fight_buff_removal::Kind::Uid(uid)) = removal.kind {
                    self.unbuffed(removal.target_id, uid);
                }
            }
            // Each takes the other's cell, known or not.
            Some(Action::Swap(swap)) => {
                if let (Some(from), Some(to)) = (self.position(source), self.position(swap.target_id)) {
                    self.set(source, to);
                    self.set(swap.target_id, from);
                }
            }
            // The carried fighter stands on its carrier's cell, known or not, and goes where it goes until moved.
            Some(Action::Carry(carry)) => {
                if let Some(cell) = self.position(source) {
                    self.set(carry.target_id, cell);
                    self.carried.push((source, carry.target_id));
                }
            }
            Some(Action::LifeLost(lost)) => {
                if let Some(read) = self.read_mut(lost.target_id) {
                    read.raw.damaged(lost.loss, lost.permanent_loss);
                }
            }
            Some(Action::LifeGained(gained)) => {
                if let Some(read) = self.read_mut(gained.target_id) {
                    read.raw.healed(gained.amount);
                }
            }
            Some(Action::Cast(cast)) => self.cast(cast, source),
            // The refresh says the points left, before or after the action: the action's are left out. A mark's
            // strike: its spell's effects follow as their own actions.
            Some(Action::Points(_) | Action::MarkStruck(_)) | None => {}
            Some(Action::Summons(summons)) => {
                let summoned = summons.fighters.as_ref().map(|fighters| fighters.summons.as_slice());
                for summon in summoned.unwrap_or_default() {
                    self.summoned(summon, source);
                }
            }
        }
    }

    /// A fighter moved onto `cell` by a walk or an action: a fighter carried leaves its carrier (inferred: no capture
    /// shows a carried fighter pushed), and what it carries goes with it.
    pub(super) fn moved(&mut self, id: i64, cell: i32) {
        let Some(cell) = on_the_map(cell) else { return };
        self.carried.retain(|&(_, carried)| carried != id);
        self.set(id, Position::Known(cell));
    }

    /// `id` and every fighter it carries, through a chain of carries, on `position`.
    fn set(&mut self, id: i64, position: Position) {
        let mut moving = vec![id];
        let mut done = Vec::new();
        while let Some(id) = moving.pop() {
            if done.contains(&id) {
                continue;
            }
            done.push(id);
            if let Some(read) = self.read_mut(id) {
                read.fighter.position = position;
            }
            moving.extend(
                (self.carried.iter())
                    .filter(|&&(carrier, _)| carrier == id)
                    .map(|&(_, carried)| carried),
            );
        }
    }

    fn position(&self, id: i64) -> Option<Position> {
        (self.fighters.iter())
            .find(|read| read.fighter.id == id)
            .map(|read| read.fighter.position)
    }

    /// A fighter `summoner` summoned, on its spawn's team. One sent again keeps the round it turned unseen, and what
    /// it was read as when the same monster: a summons gives no level.
    fn summoned(&mut self, summon: &SummonedFighter, summoner: i64) {
        let monster = summon.entity.as_ref().and_then(|entity| entity.monster.as_ref());
        let stats = summon.stats.clone().unwrap_or_default();
        let turn = self.fight.as_ref().map_or(0, |fight| fight.turn);
        for spawn in &summon.positions {
            let Some(actor) = &spawn.position else { continue };
            let cell = (actor.disposition.as_ref())
                .and_then(|disposition| disposition.cell_id)
                .and_then(on_the_map);
            let known = (self.fighters.iter()).find(|read| read.fighter.id == actor.id);
            let kind = monster.map_or(Kind::Other, |monster| Kind::Monster {
                monster: monster.monster_id,
                grade: monster.grade.unwrap_or_default(),
                level: 0,
            });
            let kind = match known.map(|read| read.fighter.kind) {
                Some(was @ Kind::Monster { monster, .. }) if matches!(kind, Kind::Monster { monster: now, .. } if now == monster) => {
                    was
                }
                _ => kind,
            };
            let since = match known.map(|read| read.fighter.position) {
                Some(Position::UnknownSince { turn: since }) => since,
                _ => turn,
            };
            let read = Read {
                fighter: Fighter {
                    id: actor.id,
                    kind,
                    team: None,
                    position: match cell {
                        Some(cell) if stats.visibility == SEEN => Position::Known(cell),
                        _ => Position::UnknownSince { turn: since },
                    },
                    alive: spawn.alive,
                    summoner: Some(if stats.summoned { stats.summoner_id } else { summoner }),
                    points: None,
                    // The server's counts, which a summon sent again does not say anew.
                    cooldowns: known.map(|read| read.fighter.cooldowns.clone()).unwrap_or_default(),
                    buffs: known.map(|read| read.fighter.buffs.clone()).unwrap_or_default(),
                },
                team: spawn.team,
                raw: super::points::Raw::shown(&stats.characteristics),
            };
            match self.read_mut(actor.id) {
                Some(known) => *known = read,
                None => self.fighters.push(read),
            }
        }
    }
}
