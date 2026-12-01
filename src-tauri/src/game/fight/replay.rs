//! The owner's game captures read through the fight's reading (`docs/fight.md`), by counts only: a capture holds the
//! account's ticket. Ignored unless `D3B_CAPTURES` names their folder.

use std::time::Instant;

use crate::fight::{Position, Team};
use crate::game::Character;
use crate::protocol::Message;
use crate::protocol::replay::{decoded, folder};

/// What the replay counted, over every connection.
#[derive(Debug, Default)]
struct Counts {
    /// Fights begun (a fight's turns started), and those where the character's own fighter was not read.
    fights: u32,
    fights_without_me: u32,
    /// Fights where the character's own fighter was not read as of its own team.
    fights_not_mine: u32,
    /// Fighters read as the fights' turns began, and those not seen.
    fighters: u32,
    not_seen: u32,
    /// Turns begun, and those of a fighter not read.
    turns: u32,
    turns_of_no_one: u32,
    /// Walks in fights by a fighter read, and those that did not start on its known cell.
    walks: u32,
    walks_elsewhere: u32,
}

#[test]
#[ignore = "needs the owner's captures: set D3B_CAPTURES to their folder"]
fn the_owners_fights_read_through_the_fights_reading() {
    let start = Instant::now();
    let mut counts = Counts::default();
    decoded(&folder(), |messages| {
        let mut character = Character::default();
        // Whether the fight under way was counted.
        let mut counted = false;
        for (at, message) in messages {
            let Some(message) = message else { continue };
            let now = start + *at;
            let before = character.view(now, 0);
            if let (Some(fight), Message::MapMovementEvent(walk)) = (&before.fight, message)
                && let Some(walker) = fight.fighters.iter().find(|fighter| fighter.id == walk.actor_id)
                && let Position::Known(cell) = walker.position
            {
                counts.walks += 1;
                counts.walks_elsewhere += u32::from(walk.cells.first() != Some(&cell));
            }
            if matches!(message, Message::ContextCreationEvent(_)) {
                counted = false;
            }
            character.apply(message, now, 0);
            let Message::FightTurnEvent(turn) = message else {
                continue;
            };
            let view = character.view(now, 0);
            let Some(fight) = view.fight else { continue };
            counts.turns += 1;
            counts.turns_of_no_one += u32::from(!fight.fighters.iter().any(|fighter| fighter.id == turn.fighter_id));
            if !counted {
                counted = true;
                counts.fights += 1;
                let me = view.who.as_ref().map(|who| who.id);
                let mine = fight.fighters.iter().find(|fighter| Some(fighter.id) == me);
                counts.fights_without_me += u32::from(mine.is_none());
                counts.fights_not_mine += u32::from(mine.is_some_and(|mine| mine.team != Some(Team::Mine)));
                counts.fighters += u32::try_from(fight.fighters.len()).unwrap_or(u32::MAX);
                counts.not_seen += u32::try_from(
                    fight
                        .fighters
                        .iter()
                        .filter(|fighter| !matches!(fighter.position, Position::Known(_)))
                        .count(),
                )
                .unwrap_or(u32::MAX);
            }
        }
    });
    eprintln!("{counts:?}");
    assert!(counts.fights > 0 && counts.turns > 0, "no fight read: {counts:?}");
    assert_eq!(counts.fights_without_me, 0, "fights without the character: {counts:?}");
    assert_eq!(
        counts.fights_not_mine, 0,
        "the character not on its own team: {counts:?}"
    );
    // Measured on 2026-12-01, 3,302 fights of 3.7.14.18: every turn is of a fighter read, the summons included (3,085
    // turns were theirs before the actions were read).
    assert_eq!(counts.turns_of_no_one, 0, "turns of a fighter not read: {counts:?}");
    // The same day: 88 of 47,961 walks start elsewhere than the known cell (11,546 of 46,391 before the actions).
    assert!(
        counts.walks_elsewhere * 200 <= counts.walks,
        "walks elsewhere: {counts:?}"
    );
    // No fighter of the C# version's captures was invisible (its D407).
    assert_eq!(counts.not_seen, 0, "fighters not seen: {counts:?}");
}

/// What the replay of life and points counted, over every connection.
#[derive(Debug, Default)]
struct LifeAndPoints {
    /// Fighters as each fight's turns began, and those whose life was not read.
    fighters: u32,
    without_life: u32,
    /// Refreshes saying a fighter's life lost, and those whose life the reading no longer had once the actions after
    /// it were read (by the next refresh of that fighter, or the turn's end).
    lives: u32,
    lives_off: u32,
    /// Refreshes saying a fighter's AP, and those whose AP spent was not the sum of the turn's AP spent (102) once the
    /// actions after it were read.
    action_points: u32,
    action_points_off: u32,
    /// Fights, and those where the character's MP differ from its own MP out of the fight (a mount equipped, but not
    /// ridden in a fight: the owner, 2026-12-01).
    fights: u32,
    movement_points_unlike: u32,
}

/// A refresh's word on one fighter, checked once the actions after it were read.
struct Said {
    fighter: i64,
    life: Option<i64>,
    spent: Option<i64>,
}

#[test]
#[ignore = "needs the owner's captures: set D3B_CAPTURES to their folder"]
fn the_owners_fights_life_and_points_read_through_the_fights_reading() {
    use crate::protocol::game::{characteristic::Kind as Characteristic, game_action_fight_event::Action};
    let start = Instant::now();
    let mut counts = LifeAndPoints::default();
    decoded(&folder(), |messages| {
        let mut character = Character::default();
        let mut counted = false;
        // Each fighter's AP spent in the turn under way, as the actions said, and the refreshes not checked yet.
        let mut spent: Vec<(i64, i64)> = Vec::new();
        let mut said: Vec<Said> = Vec::new();
        for (at, message) in messages {
            let Some(message) = message else { continue };
            let now = start + *at;
            let view = character.view(now, 0);
            let life = |id: i64| {
                (view.fight.as_ref())
                    .and_then(|fight| fight.fighters.iter().find(|fighter| fighter.id == id))
                    .and_then(|fighter| fighter.points)
                    .map(|points| points.life)
            };
            // What was said is checked at the next refresh of its fighter, or as a turn begins or ends.
            let closing = |one: &Said| match message {
                Message::FightRefreshCharacterStatsEvent(refresh) => refresh.fighter_id == one.fighter,
                Message::FightTurnEvent(_) | Message::FightTurnEndEvent(_) | Message::ContextCreationEvent(_) => true,
                _ => false,
            };
            for one in said.extract_if(.., |one| closing(one)) {
                if let Some(expected) = one.life {
                    counts.lives += 1;
                    counts.lives_off += u32::from(life(one.fighter) != Some(expected));
                }
                if let Some(expected) = one.spent {
                    let summed = spent
                        .iter()
                        .find(|(id, _)| *id == one.fighter)
                        .map_or(0, |(_, sum)| *sum);
                    counts.action_points += 1;
                    counts.action_points_off += u32::from(summed != expected);
                }
            }
            match message {
                Message::ContextCreationEvent(_) => (counted, spent) = (false, Vec::new()),
                Message::FightTurnEvent(_) => spent.clear(),
                Message::GameActionFightEvent(event) => {
                    if let (102, Some(Action::Points(points))) = (event.action_id, &event.action) {
                        match spent.iter_mut().find(|(id, _)| *id == points.target_id) {
                            Some((_, sum)) => *sum -= i64::from(points.delta),
                            None => spent.push((points.target_id, -i64::from(points.delta))),
                        }
                    }
                }
                _ => {}
            }
            character.apply(message, now, 0);
            let after = character.view(now, 0);
            if let Message::FightRefreshCharacterStatsEvent(refresh) = message {
                let read: Vec<_> = (refresh.stats.iter())
                    .flat_map(|stats| stats.characteristics.iter())
                    .collect();
                let fighter = (after.fight.as_ref())
                    .and_then(|fight| fight.fighters.iter().find(|fighter| fighter.id == refresh.fighter_id));
                said.push(Said {
                    fighter: refresh.fighter_id,
                    life: (read.iter().any(|one| one.id == 97))
                        .then(|| fighter.and_then(|fighter| fighter.points).map(|points| points.life))
                        .flatten(),
                    // A refresh saying none spent is the turn's points given back, not a spending to check.
                    spent: read.iter().find_map(|one| match (one.id, &one.kind) {
                        (1, Some(Characteristic::Usable(usable))) if usable.spent != 0 => Some(i64::from(usable.spent)),
                        _ => None,
                    }),
                });
            }
            let (Message::FightTurnEvent(_), Some(fight), false) = (message, &after.fight, counted) else {
                continue;
            };
            counted = true;
            counts.fights += 1;
            counts.fighters += u32::try_from(fight.fighters.len()).unwrap_or(u32::MAX);
            counts.without_life +=
                u32::try_from(fight.fighters.iter().filter(|one| one.points.is_none()).count()).unwrap_or(u32::MAX);
            let me = after.who.as_ref().map(|who| who.id);
            let mine = (fight.fighters.iter())
                .find(|one| Some(one.id) == me)
                .and_then(|one| one.points);
            if let (Some(mine), Some(outside)) = (mine, after.characteristics) {
                counts.movement_points_unlike += u32::from(mine.movement_points != outside.movement_points);
            }
        }
    });
    eprintln!("{counts:?}");
    assert!(counts.lives > 0 && counts.action_points > 0, "nothing read: {counts:?}");
    assert_eq!(counts.without_life, 0, "fighters without life: {counts:?}");
    // Measured on 2026-12-01, 3,302 fights of 3.7.14.18: 30 of 4,117 lives and 50 of 38,500 AP spent off.
    assert!(counts.lives_off * 100 <= counts.lives, "lives off: {counts:?}");
    assert!(
        counts.action_points_off * 200 <= counts.action_points,
        "AP off: {counts:?}"
    );
    // The same day: the character's MP in each fight are its MP out of it, a mount equipped or not.
    assert_eq!(
        counts.movement_points_unlike, 0,
        "MP unlike out of the fight: {counts:?}"
    );
}
