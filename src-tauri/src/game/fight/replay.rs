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
    /// Deaths by another fighter's blow, and those of a fighter the reading still had alive with life left: a damage
    /// the reading left out, or counted short, shows here (a summon ending itself, its own death's source, is left out).
    deaths: u32,
    deaths_with_life: u32,
    /// Turns begun by a fighter the reading had alive at 0 life: a damage counted too high shows here.
    turns_at_no_life: u32,
    /// Fights, and those where the character's MP differ from its own MP out of the fight (a mount equipped, but not
    /// ridden in a fight: the owner, 2026-12-01).
    fights: u32,
    movement_points_compared: u32,
    movement_points_unlike: u32,
}

#[test]
#[ignore = "needs the owner's captures: set D3B_CAPTURES to their folder"]
fn the_owners_fights_life_and_points_read_through_the_fights_reading() {
    use crate::protocol::game::game_action_fight_event::Action;
    let start = Instant::now();
    let mut counts = LifeAndPoints::default();
    decoded(&folder(), |messages| {
        let mut character = Character::default();
        let mut counted = false;
        for (at, message) in messages {
            let Some(message) = message else { continue };
            let now = start + *at;
            if let Message::GameActionFightEvent(event) = message
                && let Some(Action::Death(death)) = &event.action
                && event.source_id != death.target_id
                && let Some(fight) = character.view(now, 0).fight
                && let Some(points) = (fight.fighters.iter())
                    .find(|fighter| fighter.id == death.target_id)
                    .and_then(|fighter| fighter.points)
            {
                counts.deaths += 1;
                counts.deaths_with_life += u32::from(points.life > 0);
            }
            if let Message::FightTurnEvent(turn) = message
                && let Some(fight) = character.view(now, 0).fight
                && let Some(fighter) = fight.fighters.iter().find(|fighter| fighter.id == turn.fighter_id)
            {
                counts.turns_at_no_life +=
                    u32::from(fighter.alive && fighter.points.is_some_and(|points| points.life == 0));
            }
            if matches!(message, Message::ContextCreationEvent(_)) {
                counted = false;
            }
            character.apply(message, now, 0);
            let view = character.view(now, 0);
            let (Message::FightTurnEvent(_), Some(fight), false) = (message, &view.fight, counted) else {
                continue;
            };
            counted = true;
            counts.fights += 1;
            counts.fighters += u32::try_from(fight.fighters.len()).unwrap_or(u32::MAX);
            counts.without_life +=
                u32::try_from(fight.fighters.iter().filter(|one| one.points.is_none()).count()).unwrap_or(u32::MAX);
            let me = view.who.as_ref().map(|who| who.id);
            let mine = (fight.fighters.iter())
                .find(|one| Some(one.id) == me)
                .and_then(|one| one.points);
            if let (Some(mine), Some(outside)) = (mine, view.characteristics) {
                counts.movement_points_compared += 1;
                counts.movement_points_unlike += u32::from(mine.movement_points != Some(outside.movement_points));
            }
        }
    });
    eprintln!("{counts:?}");
    assert!(
        counts.deaths > 0 && counts.movement_points_compared > 0,
        "nothing read: {counts:?}"
    );
    assert_eq!(counts.without_life, 0, "fighters without life: {counts:?}");
    // Measured on 2026-12-01, 3,302 fights of 3.7.14.18: 69 of 7,054 deaths of a fighter the reading had with life.
    assert!(
        counts.deaths_with_life * 50 <= counts.deaths,
        "deaths with life: {counts:?}"
    );
    // The same day: 74 turns begun by a fighter the reading had at 0 life.
    assert!(
        counts.turns_at_no_life * 50 <= counts.deaths,
        "turns at no life: {counts:?}"
    );
    // The same day: the character's MP in each fight are its MP out of it, a mount equipped or not.
    assert_eq!(
        counts.movement_points_unlike, 0,
        "MP unlike out of the fight: {counts:?}"
    );
}

/// What the replay of casts counted, over every connection.
#[derive(Debug, Default)]
struct CastsAnswered {
    /// Casts asked in a fight, and how the reading saw each answered: by the playing fighter's cast, on the cell asked
    /// or not, by a refusal, or by nothing before the next ask, the turn's end or the fight's.
    asked: u32,
    cast: u32,
    cast_elsewhere: u32,
    refused: u32,
    unanswered: u32,
    /// Casts read, and those whose weapon or spell disagrees with the action's id (303 a weapon's blow, 300 a spell).
    read: u32,
    unlike_their_action: u32,
}

#[test]
#[ignore = "needs the owner's captures: set D3B_CAPTURES to their folder"]
fn the_owners_fights_casts_read_through_the_fights_reading() {
    let start = Instant::now();
    let mut counts = CastsAnswered::default();
    decoded(&folder(), |messages| {
        let mut character = Character::default();
        let mut asked: Option<i32> = None;
        for (at, message) in messages {
            let Some(message) = message else { continue };
            let now = start + *at;
            let before = character.view(now, 0).fight;
            let ends = matches!(
                message,
                Message::GameActionFightCastRequest(_)
                    | Message::FightTurnEvent(_)
                    | Message::FightTurnEndEvent(_)
                    | Message::ContextCreationEvent(_)
            );
            if ends && asked.take().is_some() {
                counts.unanswered += 1;
            }
            character.apply(message, now, 0);
            let Some(after) = character.view(now, 0).fight else {
                continue;
            };
            let (casts, refusals) = before.map_or((0, 0), |fight| (fight.casts.len(), fight.refusals.len()));
            if let Message::GameActionFightCastRequest(request) = message {
                counts.asked += 1;
                asked = Some(request.cell_id);
            }
            if let (Message::GameActionFightEvent(event), Some(cast)) = (message, after.casts.get(casts)) {
                counts.read += 1;
                let weapon = event.action_id == 303;
                counts.unlike_their_action += u32::from(weapon != cast.spell.is_none());
                if after.playing == Some(cast.caster)
                    && let Some(cell) = asked.take()
                {
                    counts.cast += 1;
                    counts.cast_elsewhere += u32::from(cell != cast.cell);
                }
            }
            if after.refusals.len() > refusals {
                counts.refused += 1;
                asked = None;
            }
        }
    });
    eprintln!("{counts:?}");
    assert!(counts.asked > 0 && counts.read > 0, "nothing read: {counts:?}");
    assert_eq!(
        counts.unlike_their_action, 0,
        "a weapon's blow read as a spell, or back: {counts:?}"
    );
    assert!(
        counts.cast_elsewhere * 100 <= counts.cast,
        "casts elsewhere than asked: {counts:?}"
    );
    assert!(
        counts.unanswered * 20 <= counts.asked,
        "casts asked unanswered: {counts:?}"
    );
}

/// What the replay of cooldowns counted, over every connection.
#[derive(Debug, Default)]
struct Cooldowns {
    /// Refreshes by whose cooldowns they say: the character's, a summon of its, an ally's, an enemy's.
    mine: u32,
    my_summons: u32,
    allies: u32,
    enemies: u32,
    /// Refreshes of a fighter not read yet, which the reading leaves out.
    of_no_one: u32,
    /// Spells cast by a fighter whose cooldowns the server tells, and those cast while the reading had the spell
    /// waiting: a count the reading kept too high shows here, the server never letting a spell be cast early. A count
    /// lost (`main`'s D480) or lowered too soon does not: the unit tests guard those.
    casts: u32,
    cast_while_waiting: u32,
}

#[test]
#[ignore = "needs the owner's captures: set D3B_CAPTURES to their folder"]
fn the_owners_fights_cooldowns_read_through_the_fights_reading() {
    use crate::protocol::game::fight_cast::Kind;
    use crate::protocol::game::game_action_fight_event::Action;
    let start = Instant::now();
    let mut counts = Cooldowns::default();
    decoded(&folder(), |messages| {
        let mut character = Character::default();
        for (at, message) in messages {
            let Some(message) = message else { continue };
            let now = start + *at;
            let view = character.view(now, 0);
            let me = view.who.as_ref().map(|who| who.id);
            if let Some(fight) = &view.fight {
                let fighter = |id: i64| fight.fighters.iter().find(|fighter| fighter.id == id);
                if let Message::RefreshCooldownEvent(refresh) = message {
                    let Some(fighter) = fighter(refresh.fighter_id) else {
                        counts.of_no_one += 1;
                        character.apply(message, now, 0);
                        continue;
                    };
                    let count = if Some(fighter.id) == me {
                        &mut counts.mine
                    } else if me.is_some() && fighter.summoner == me {
                        &mut counts.my_summons
                    } else if fighter.team == Some(Team::Mine) {
                        &mut counts.allies
                    } else {
                        &mut counts.enemies
                    };
                    *count += 1;
                }
                if let Message::GameActionFightEvent(event) = message
                    && let Some(Action::Cast(cast)) = &event.action
                    && let Some(Kind::Spell(spell)) = &cast.kind
                    && let Some(fighter) = fighter(event.source_id)
                    && !fighter.cooldowns.is_empty()
                {
                    counts.casts += 1;
                    let waiting = (fighter.cooldowns.iter()).any(|one| one.spell == spell.spell_id && one.rounds > 0);
                    counts.cast_while_waiting += u32::from(waiting);
                }
            }
            character.apply(message, now, 0);
        }
    });
    eprintln!("{counts:?}");
    assert!(counts.mine > 0 && counts.casts > 0, "nothing read: {counts:?}");
    assert!(
        counts.cast_while_waiting * 100 <= counts.casts,
        "cast while waiting: {counts:?}"
    );
}

/// What the replay of buffs counted, over every connection.
#[derive(Debug, Default)]
struct Buffs {
    /// Buffs given, those to a fighter read, and those of the whole fight.
    given: u32,
    given_to_a_fighter: u32,
    whole_fight: u32,
    /// Buffs the server ends or removes by their uid, those it named again (a removal, then its end), and those the
    /// reading no longer held otherwise: a buff let go before the server's word shows here.
    ended: u32,
    ended_again: u32,
    ended_not_held: u32,
    /// Buffs held by the living as each turn begins, summed, and those whose round to end is already past: a buff the
    /// reading kept after the server's end shows here.
    held: u64,
    held_past_their_round: u64,
}

#[test]
#[ignore = "needs the owner's captures: set D3B_CAPTURES to their folder"]
fn the_owners_fights_buffs_read_through_the_fights_reading() {
    use crate::protocol::game::fight_buff_removal::Kind;
    use crate::protocol::game::game_action_fight_event::Action;
    let start = Instant::now();
    let mut counts = Buffs::default();
    decoded(&folder(), |messages| {
        let mut character = Character::default();
        let mut ended_by_the_server: Vec<(i64, i32)> = Vec::new();
        for (at, message) in messages {
            let Some(message) = message else { continue };
            let now = start + *at;
            if let Some(fight) = character.view(now, 0).fight {
                let holds = |target: i64, uid: i32| {
                    (fight.fighters.iter()).any(|one| one.id == target && one.buffs.iter().any(|buff| buff.uid == uid))
                };
                let ended = match message {
                    Message::FightBuffEndEvent(ended) => Some((ended.target_id, ended.uid)),
                    Message::GameActionFightEvent(event) => match &event.action {
                        Some(Action::BuffRemoval(removal)) => {
                            removal.kind.map(|Kind::Uid(uid)| (removal.target_id, uid))
                        }
                        _ => None,
                    },
                    _ => None,
                };
                if let Some((target, uid)) = ended {
                    counts.ended += 1;
                    if ended_by_the_server.contains(&(target, uid)) {
                        counts.ended_again += 1;
                    } else {
                        counts.ended_not_held += u32::from(!holds(target, uid));
                        ended_by_the_server.push((target, uid));
                    }
                }
                if let Message::FightEffectsEvent(effects) = message
                    && let Some(buff) = effects.given.as_ref().and_then(|given| given.buff.as_ref())
                {
                    counts.given += 1;
                    counts.given_to_a_fighter += u32::from(fight.fighters.iter().any(|one| one.id == buff.target_id));
                    counts.whole_fight += u32::from(buff.end.is_some_and(|end| end.round < 0));
                    ended_by_the_server.retain(|&ended| ended != (buff.target_id, buff.uid));
                }
            }
            if matches!(message, Message::ContextCreationEvent(_)) {
                ended_by_the_server.clear();
            }
            character.apply(message, now, 0);
            if let (Message::FightTurnEvent(_), Some(fight)) = (message, character.view(now, 0).fight) {
                for buff in fight.fighters.iter().filter(|one| one.alive).flat_map(|one| &one.buffs) {
                    counts.held += 1;
                    counts.held_past_their_round += u64::from(buff.ends.is_some_and(|ends| ends.round < fight.turn));
                }
            }
        }
    });
    eprintln!("{counts:?}");
    assert!(counts.given > 0 && counts.ended > 0, "nothing read: {counts:?}");
    assert_eq!(
        counts.given_to_a_fighter, counts.given,
        "buffs of no fighter: {counts:?}"
    );
    assert!(
        counts.ended_not_held * 100 <= counts.ended,
        "buffs ended not held: {counts:?}"
    );
    // Measured on 2026-12-01: 18 of 1,718,249, and 107,894 with the server's ends left out.
    assert!(
        counts.held_past_their_round * 100 <= counts.held,
        "buffs held past their end: {counts:?}"
    );
}

/// What the replay of marks counted, over every connection.
#[derive(Debug, Default)]
struct Marks {
    /// Marks set, by kind: glyphs, traps, walls, portals, runes, others; and the traps hidden from the character.
    set: [u32; 6],
    hidden: u32,
    /// Marks the server named as they struck or went, and those the reading did not hold: a mark missed or let go
    /// shows here.
    named: u32,
    named_not_held: u32,
    /// Marks held as each turn begins, summed, and those whose round to end is already past: a mark the server took
    /// back that the reading kept shows here.
    held: u32,
    held_past_their_round: u32,
}

#[test]
#[ignore = "needs the owner's captures: set D3B_CAPTURES to their folder"]
fn the_owners_fights_marks_read_through_the_fights_reading() {
    use crate::protocol::game::game_action_fight_event::Action;
    let start = Instant::now();
    let mut counts = Marks::default();
    decoded(&folder(), |messages| {
        let mut character = Character::default();
        for (at, message) in messages {
            let Some(message) = message else { continue };
            let now = start + *at;
            let before = character.view(now, 0).fight;
            if let (Message::GameActionFightEvent(event), Some(fight)) = (message, &before) {
                let named = match &event.action {
                    Some(Action::MarkStruck(struck)) => Some(struck.mark_id),
                    Some(Action::MarkRemoved(removed)) => Some(removed.mark_id),
                    Some(Action::MarkSet(set)) => {
                        let mark = set.mark.clone().unwrap_or_default();
                        let kind = usize::try_from(mark.r#type).map_or(5, |kind| kind.min(5));
                        counts.set[kind] += 1;
                        counts.hidden += u32::from(mark.impact_cell == -1);
                        None
                    }
                    _ => None,
                };
                if let Some(id) = named {
                    counts.named += 1;
                    counts.named_not_held += u32::from(!fight.marks.iter().any(|mark| mark.id == id));
                }
            }
            character.apply(message, now, 0);
            if let (Message::FightTurnEvent(_), Some(fight)) = (message, character.view(now, 0).fight) {
                for mark in &fight.marks {
                    counts.held += 1;
                    counts.held_past_their_round += u32::from(mark.ends.is_some_and(|ends| ends.round < fight.turn));
                }
            }
        }
    });
    eprintln!("{counts:?}");
    assert!(counts.named > 0, "nothing read: {counts:?}");
    assert!(
        counts.named_not_held * 100 <= counts.named,
        "marks named not held: {counts:?}"
    );
    assert!(
        counts.held_past_their_round * 100 <= counts.held,
        "marks held past their end: {counts:?}"
    );
}
