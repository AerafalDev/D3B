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
    /// Of those, the turns of a character (a positive id), and of a fighter the turns' order lists.
    characters_of_no_one: u32,
    listed_of_no_one: u32,
    /// Walks in fights by a fighter read, and those that did not start on its known cell: pushes and teleports are
    /// read with the fight's actions, the next PR.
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
        // Whether the fight under way was counted, and the fighters its turns' order lists.
        let mut counted = false;
        let mut listed: Vec<i64> = Vec::new();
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
            match message {
                Message::ContextCreationEvent(_) => (counted, listed) = (false, Vec::new()),
                Message::FightTurnListEvent(list) => listed.extend(
                    list.entries
                        .iter()
                        .filter_map(|entry| entry.fighter.as_ref())
                        .map(|fighter| fighter.fighter_id),
                ),
                _ => {}
            }
            character.apply(message, now, 0);
            let Message::FightTurnEvent(turn) = message else {
                continue;
            };
            let view = character.view(now, 0);
            let Some(fight) = view.fight else { continue };
            counts.turns += 1;
            if !fight.fighters.iter().any(|fighter| fighter.id == turn.fighter_id) {
                counts.turns_of_no_one += 1;
                counts.characters_of_no_one += u32::from(turn.fighter_id > 0);
                counts.listed_of_no_one += u32::from(listed.contains(&turn.fighter_id));
            }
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
    // Measured on 2026-12-01, 3,302 fights of 3.7.14.18: 3,085 of 44,514 turns are of a fighter never shown, each a
    // monster the turns' order lists, never a character: a summon, which comes with the fight's actions (the next PR).
    assert_eq!(
        counts.characters_of_no_one, 0,
        "a character's turn not read: {counts:?}"
    );
    assert_eq!(
        counts.turns_of_no_one, counts.listed_of_no_one,
        "a turn of a fighter not even listed: {counts:?}"
    );
    // The same day: 11,546 of 46,391 walks start elsewhere than the known cell, pushes and teleports not read yet.
    // The fight's actions bring this down; until then it may not grow.
    assert!(
        counts.walks_elsewhere * 100 <= counts.walks * 25,
        "walks elsewhere: {counts:?}"
    );
    // No fighter of the C# version's captures was invisible (its D407).
    assert_eq!(counts.not_seen, 0, "fighters not seen: {counts:?}");
}
