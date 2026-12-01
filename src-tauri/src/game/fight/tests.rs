use super::*;
use crate::protocol::game::{
    AiFighter, CompanionFighter, ContextCreationEvent, EntitiesDispositionEvent, FightActorInformation, FightCarry,
    FightCharacteristics, FightDeath, FightFighter, FightFighterShowEvent, FightNewRoundEvent,
    FightPlacementPossiblePositionsEvent, FightSlide, FightStartEvent, FightStartingEvent, FightSummons, FightSwap,
    FightSynchronizeEvent, FightTeleport, FightThrow, FightTurnEndEvent, FightTurnEntry, FightTurnEvent,
    FightTurnFighter, FightTurnListEvent, FighterCharacter, FighterDisposition, FighterSpawn, GameActionFightEvent,
    MapMovementEvent, MonsterFighter, NamedFighter, SummonActor, SummonSpawn, SummonedEntity, SummonedFighter,
    SummonedFighters, SummonedMonster, game_action_fight_event::Action,
};

const ME: i64 = 7;

fn context(context: GameContext) -> Message {
    Message::ContextCreationEvent(ContextCreationEvent {
        context: context as i32,
    })
}

/// A fighter of `team` on `cell`, seen unless `visibility` says otherwise.
fn actor(id: i64, team: i32, cell: i32, kind: fight_fighter::Kind, visibility: i32) -> FightActor {
    FightActor {
        id,
        disposition: Some(FighterDisposition {
            entity_id: None,
            cell_id: Some(cell),
        }),
        information: Some(FightActorInformation {
            fighter: Some(FightFighter {
                kind: Some(kind),
                stats: Some(FightCharacteristics {
                    visibility,
                    summoned: false,
                    summoner_id: 0,
                    characteristics: Vec::new(),
                }),
                spawn: Some(FighterSpawn { alive: true, team }),
            }),
        }),
    }
}

fn character(breed: i32, level: i32) -> fight_fighter::Kind {
    fight_fighter::Kind::Named(NamedFighter {
        character: Some(FighterCharacter { breed_id: breed, level }),
    })
}

fn monster(id: i32) -> fight_fighter::Kind {
    fight_fighter::Kind::Ai(AiFighter {
        monster: Some(MonsterFighter {
            grade: 3,
            level: 12,
            monster_id: id,
        }),
    })
}

fn shown(actor: FightActor) -> Message {
    Message::FightFighterShowEvent(FightFighterShowEvent { fighter: Some(actor) })
}

fn read(messages: &[Message]) -> Reading {
    let mut reading = Reading::default();
    for message in messages {
        reading.apply(message, Some(ME));
    }
    reading
}

/// A fight of the character (team 0, cell 300) against a monster (team 1, cell 320), placed.
fn placed() -> Vec<Message> {
    vec![
        context(GameContext::Fight),
        Message::FightStartingEvent(FightStartingEvent {
            attacker_id: ME,
            defender_id: -20,
            fight_id: 41,
        }),
        Message::FightPlacementPossiblePositionsEvent(FightPlacementPossiblePositionsEvent { cells: None, team: 0 }),
        shown(actor(ME, 0, 300, character(9, 42), SEEN)),
        shown(actor(-1, 1, 320, monster(98), SEEN)),
    ]
}

fn fighter(reading: &Reading, id: i64) -> Fighter {
    let fight = reading.view().unwrap_or_else(|| panic!("no fight"));
    fight
        .fighters
        .into_iter()
        .find(|fighter| fighter.id == id)
        .unwrap_or_else(|| panic!("no fighter {id}"))
}

#[test]
fn out_of_a_fight_there_is_none() {
    assert_eq!(Reading::default().view(), None);
    assert_eq!(read(&[context(GameContext::Roleplay)]).view(), None);
    // A fight's message out of a fight's context is not read.
    assert_eq!(read(&[shown(actor(ME, 0, 300, character(9, 42), SEEN))]).view(), None);
}

#[test]
fn a_fights_context_starts_one_and_the_roleplays_ends_it() {
    let started = read(&[context(GameContext::Fight)]);
    assert_eq!(started.view(), Some(Fight::default()));
    let mut messages = placed();
    messages.push(context(GameContext::Roleplay));
    assert_eq!(read(&messages).view(), None);
}

#[test]
fn the_fighters_are_read_with_what_they_are_their_team_and_cell() {
    let reading = read(&placed());
    let fight = reading.view().unwrap_or_else(|| panic!("no fight"));
    assert_eq!(fight.id, Some(41));
    assert!(!fight.started);
    // Alive and the summoner are the turns' and the summon's tests.
    let read: Vec<_> = (fight.fighters.iter())
        .map(|one| (one.id, one.kind, one.team, one.position))
        .collect();
    let mine = (
        ME,
        Kind::Character { breed: 9, level: 42 },
        Some(Team::Mine),
        Position::Known(300),
    );
    assert_eq!(read[0], mine);
    let theirs = Kind::Monster {
        monster: 98,
        grade: 3,
        level: 12,
    };
    assert_eq!(read[1..], [(-1, theirs, Some(Team::Theirs), Position::Known(320))]);
}

#[test]
fn the_characters_team_comes_from_its_fighter_without_the_placement() {
    // Shown first, the monster's team is settled once the character's own fighter says which is its.
    let reading = read(&[
        context(GameContext::Fight),
        shown(actor(-1, 0, 320, monster(98), SEEN)),
        shown(actor(ME, 1, 300, character(9, 42), SEEN)),
    ]);
    assert_eq!(fighter(&reading, -1).team, Some(Team::Theirs));
    assert_eq!(fighter(&reading, ME).team, Some(Team::Mine));
}

#[test]
fn a_summon_and_a_companion_are_read_as_such() {
    let mut summon = actor(-2, 0, 301, monster(4), SEEN);
    if let Some(stats) = summon
        .information
        .as_mut()
        .and_then(|information| information.fighter.as_mut())
        .and_then(|fighter| fighter.stats.as_mut())
    {
        stats.summoned = true;
        stats.summoner_id = ME;
    }
    let companion = fight_fighter::Kind::Companion(CompanionFighter { master_id: ME });
    let mut messages = placed();
    messages.extend([shown(summon), shown(actor(-3, 0, 302, companion, SEEN))]);
    let reading = read(&messages);
    assert_eq!(fighter(&reading, -2).summoner, Some(ME));
    assert_eq!(fighter(&reading, -2).team, Some(Team::Mine));
    assert_eq!(fighter(&reading, -3).kind, Kind::Companion { master: ME });
}

#[test]
fn a_fighter_not_seen_has_no_known_cell() {
    let mut messages = placed();
    messages.extend([
        Message::FightNewRoundEvent(FightNewRoundEvent { round: 3 }),
        shown(actor(-4, 1, 330, monster(98), 1)),
    ]);
    let reading = read(&messages);
    assert_eq!(fighter(&reading, -4).position, Position::UnknownSince { turn: 3 });
}

#[test]
fn a_fighter_moves_with_the_dispositions_and_its_walks() {
    let mut messages = placed();
    messages.extend([
        Message::EntitiesDispositionEvent(EntitiesDispositionEvent {
            dispositions: vec![
                FighterDisposition {
                    entity_id: Some(ME),
                    cell_id: Some(310),
                },
                // Not one of a map's cells: left out.
                FighterDisposition {
                    entity_id: Some(-1),
                    cell_id: Some(900),
                },
            ],
        }),
        Message::MapMovementEvent(MapMovementEvent {
            cells: vec![320, 334, 348],
            actor_id: -1,
        }),
    ]);
    let reading = read(&messages);
    assert_eq!(fighter(&reading, ME).position, Position::Known(310));
    assert_eq!(fighter(&reading, -1).position, Position::Known(348));
}

#[test]
fn the_turns_say_the_round_who_plays_and_who_died() {
    let mut messages = placed();
    messages.extend([
        Message::FightStartEvent(FightStartEvent {}),
        Message::FightNewRoundEvent(FightNewRoundEvent { round: 1 }),
        Message::FightTurnEvent(FightTurnEvent {
            duration: 300,
            fighter_id: ME,
            round: 1,
        }),
    ]);
    let playing = read(&messages);
    let fight = playing.view().unwrap_or_else(|| panic!("no fight"));
    assert!(fight.started);
    assert_eq!((fight.turn, fight.playing), (1, Some(ME)));

    // Another fighter's end leaves the turn as it is; its own ends it.
    messages.push(Message::FightTurnEndEvent(FightTurnEndEvent { fighter_id: -1 }));
    assert_eq!(read(&messages).view().and_then(|fight| fight.playing), Some(ME));
    messages.push(Message::FightTurnEndEvent(FightTurnEndEvent { fighter_id: ME }));
    messages.push(Message::FightTurnListEvent(FightTurnListEvent {
        entries: vec![
            FightTurnEntry {
                fighter: Some(FightTurnFighter {
                    fighter_id: ME,
                    dead: false,
                }),
            },
            FightTurnEntry {
                fighter: Some(FightTurnFighter {
                    fighter_id: -1,
                    dead: true,
                }),
            },
        ],
    }));
    let ended = read(&messages);
    assert_eq!(ended.view().and_then(|fight| fight.playing), None);
    assert!(fighter(&ended, ME).alive);
    assert!(!fighter(&ended, -1).alive);
}

#[test]
fn the_synchronization_replaces_every_fighter() {
    let mut messages = placed();
    messages.push(Message::FightSynchronizeEvent(FightSynchronizeEvent {
        fighters: vec![actor(ME, 0, 305, character(9, 42), SEEN)],
    }));
    let fight = read(&messages).view().unwrap_or_else(|| panic!("no fight"));
    assert_eq!(fight.fighters.len(), 1);
    assert_eq!(fight.fighters[0].position, Position::Known(305));
}

#[test]
fn no_team_is_claimed_before_the_characters_is_known() {
    let reading = read(&[context(GameContext::Fight), shown(actor(-1, 1, 320, monster(98), SEEN))]);
    assert_eq!(fighter(&reading, -1).team, None);
}

#[test]
fn the_fights_start_ends_the_placement() {
    let mut messages = placed();
    messages.push(Message::FightStartEvent(FightStartEvent {}));
    let fight = read(&messages).view().unwrap_or_else(|| panic!("no fight"));
    assert!(fight.started);
    assert_eq!(fight.turn, 0);
}

#[test]
fn a_fighter_shown_again_replaces_what_was_read_of_it() {
    let mut messages = placed();
    messages.push(shown(actor(-1, 1, 334, monster(98), SEEN)));
    let fight = read(&messages).view().unwrap_or_else(|| panic!("no fight"));
    assert_eq!(fight.fighters.len(), 2);
    assert_eq!(fighter(&read(&messages), -1).position, Position::Known(334));
}

#[test]
fn a_fighter_still_unseen_keeps_the_round_it_turned_so() {
    let mut messages = placed();
    messages.extend([
        Message::FightNewRoundEvent(FightNewRoundEvent { round: 2 }),
        shown(actor(-1, 1, 320, monster(98), 1)),
        Message::FightNewRoundEvent(FightNewRoundEvent { round: 5 }),
        Message::FightSynchronizeEvent(FightSynchronizeEvent {
            fighters: vec![
                actor(ME, 0, 300, character(9, 42), SEEN),
                actor(-1, 1, 320, monster(98), 1),
            ],
        }),
    ]);
    assert_eq!(
        fighter(&read(&messages), -1).position,
        Position::UnknownSince { turn: 2 }
    );
}

fn action(source: i64, action: Action) -> Message {
    Message::GameActionFightEvent(GameActionFightEvent {
        action: Some(action),
        action_id: 0,
        source_id: source,
    })
}

#[test]
fn a_fighter_killed_is_dead() {
    let mut messages = placed();
    messages.push(action(ME, Action::Death(FightDeath { target_id: -1 })));
    assert!(!fighter(&read(&messages), -1).alive);
}

#[test]
fn a_slide_and_a_teleport_move_their_target() {
    let mut messages = placed();
    messages.extend([
        action(
            ME,
            Action::Slide(FightSlide {
                target_id: -1,
                from_cell: 320,
                to_cell: 348,
            }),
        ),
        action(
            ME,
            Action::Teleport(FightTeleport {
                cell_id: 280,
                target_id: ME,
            }),
        ),
        // Not one of a map's cells: left out.
        action(
            ME,
            Action::Teleport(FightTeleport {
                cell_id: 600,
                target_id: -1,
            }),
        ),
    ]);
    let reading = read(&messages);
    assert_eq!(fighter(&reading, -1).position, Position::Known(348));
    assert_eq!(fighter(&reading, ME).position, Position::Known(280));
}

#[test]
fn a_swap_exchanges_the_cells() {
    let mut messages = placed();
    messages.push(action(ME, Action::Swap(FightSwap { target_id: -1 })));
    let reading = read(&messages);
    assert_eq!(fighter(&reading, ME).position, Position::Known(320));
    assert_eq!(fighter(&reading, -1).position, Position::Known(300));
}

#[test]
fn a_fighter_carried_goes_with_its_carrier_until_thrown() {
    let mut messages = placed();
    messages.extend([
        action(
            ME,
            Action::Carry(FightCarry {
                target_id: -1,
                cell_id: 320,
            }),
        ),
        Message::MapMovementEvent(MapMovementEvent {
            cells: vec![300, 314],
            actor_id: ME,
        }),
    ]);
    assert_eq!(fighter(&read(&messages), -1).position, Position::Known(314));
    messages.extend([
        action(
            ME,
            Action::Throw(FightThrow {
                target_id: -1,
                cell_id: 342,
            }),
        ),
        Message::MapMovementEvent(MapMovementEvent {
            cells: vec![314, 328],
            actor_id: ME,
        }),
    ]);
    let reading = read(&messages);
    assert_eq!(fighter(&reading, -1).position, Position::Known(342));
    assert_eq!(fighter(&reading, ME).position, Position::Known(328));
}

/// A summons by the character of fighter -5, of `team`, seen or not, its summoner named or not.
fn summons(team: i32, visibility: i32, named: bool) -> Message {
    let position = Some(SummonActor {
        id: -5,
        disposition: Some(FighterDisposition {
            entity_id: None,
            cell_id: Some(301),
        }),
    });
    let summon = SummonedFighter {
        entity: Some(SummonedEntity {
            monster: Some(SummonedMonster {
                grade: Some(2),
                monster_id: 3958,
            }),
        }),
        stats: Some(FightCharacteristics {
            visibility,
            summoned: named,
            summoner_id: if named { ME } else { 0 },
            characteristics: Vec::new(),
        }),
        positions: vec![SummonSpawn {
            alive: true,
            team,
            position,
        }],
    };
    action(
        ME,
        Action::Summons(FightSummons {
            fighters: Some(SummonedFighters { summons: vec![summon] }),
        }),
    )
}

#[test]
fn a_summon_comes_into_the_fight_with_its_summoner() {
    let mut messages = placed();
    messages.push(summons(0, SEEN, true));
    let summoned = fighter(&read(&messages), -5);
    assert_eq!(
        summoned.kind,
        Kind::Monster {
            monster: 3958,
            grade: 2,
            level: 0
        }
    );
    assert_eq!(
        (summoned.team, summoned.position),
        (Some(Team::Mine), Position::Known(301))
    );
    assert_eq!(summoned.summoner, Some(ME));
    // Its summoner unnamed, the source is.
    let mut messages = placed();
    messages.push(summons(0, SEEN, false));
    assert_eq!(fighter(&read(&messages), -5).summoner, Some(ME));
}

#[test]
fn a_summon_is_on_its_spawns_team_and_may_be_unseen() {
    let mut messages = placed();
    messages.extend([
        Message::FightNewRoundEvent(FightNewRoundEvent { round: 2 }),
        summons(1, 1, true),
    ]);
    let summoned = fighter(&read(&messages), -5);
    assert_eq!(
        (summoned.team, summoned.position),
        (Some(Team::Theirs), Position::UnknownSince { turn: 2 })
    );
    // Sent again later, it keeps the round it turned unseen and what it was read as.
    messages.extend([
        Message::FightNewRoundEvent(FightNewRoundEvent { round: 4 }),
        summons(1, 1, true),
    ]);
    assert_eq!(
        fighter(&read(&messages), -5).position,
        Position::UnknownSince { turn: 2 }
    );
}

#[test]
fn a_swap_with_an_unseen_fighter_leaves_no_cell_known_that_was_left() {
    let mut messages = placed();
    messages.extend([
        Message::FightNewRoundEvent(FightNewRoundEvent { round: 2 }),
        shown(actor(-4, 1, 330, monster(98), 1)),
        action(ME, Action::Swap(FightSwap { target_id: -4 })),
    ]);
    let reading = read(&messages);
    assert_eq!(fighter(&reading, ME).position, Position::UnknownSince { turn: 2 });
    assert_eq!(fighter(&reading, -4).position, Position::Known(300));
}

#[test]
fn a_fighter_carried_by_an_unseen_carrier_is_unseen() {
    let mut messages = placed();
    messages.extend([
        Message::FightNewRoundEvent(FightNewRoundEvent { round: 2 }),
        shown(actor(-4, 1, 330, monster(98), 1)),
        action(
            -4,
            Action::Carry(FightCarry {
                target_id: -1,
                cell_id: 320,
            }),
        ),
    ]);
    assert_eq!(
        fighter(&read(&messages), -1).position,
        Position::UnknownSince { turn: 2 }
    );
}

#[test]
fn a_carry_ends_as_its_carrier_dies_or_its_carried_is_moved() {
    let carry = action(
        ME,
        Action::Carry(FightCarry {
            target_id: -1,
            cell_id: 320,
        }),
    );
    let walk = Message::MapMovementEvent(MapMovementEvent {
        cells: vec![300, 314],
        actor_id: ME,
    });
    let mut slid = placed();
    slid.extend([
        carry.clone(),
        action(
            ME,
            Action::Slide(FightSlide {
                target_id: ME,
                from_cell: 300,
                to_cell: 286,
            }),
        ),
    ]);
    assert_eq!(
        fighter(&read(&slid), -1).position,
        Position::Known(286),
        "a slide takes the carried along"
    );
    for end in [
        action(ME, Action::Death(FightDeath { target_id: ME })),
        action(
            ME,
            Action::Teleport(FightTeleport {
                cell_id: 280,
                target_id: -1,
            }),
        ),
    ] {
        let mut messages = placed();
        messages.extend([carry.clone(), end, walk.clone()]);
        assert_ne!(fighter(&read(&messages), -1).position, Position::Known(314));
    }
    // A throw of a fighter not carried moves it all the same.
    let mut messages = placed();
    messages.push(action(
        ME,
        Action::Throw(FightThrow {
            target_id: -1,
            cell_id: 342,
        }),
    ));
    assert_eq!(fighter(&read(&messages), -1).position, Position::Known(342));
}

mod points {
    use super::*;
    use crate::fight::Points;
    use crate::protocol::game::{
        Characteristic, CharacteristicValue, DetailedCharacteristic, FightLifeGained, FightLifeLost,
        FightRefreshCharacterStatsEvent, UsableCharacteristic, characteristic,
    };

    fn detailed(id: i32, number: i32) -> Characteristic {
        let detailed = DetailedCharacteristic {
            number_1: number,
            ..DetailedCharacteristic::default()
        };
        Characteristic {
            id,
            kind: Some(characteristic::Kind::Detailed(detailed)),
        }
    }

    fn lost(total: i64) -> Characteristic {
        let value = CharacteristicValue { number_1: 0, total };
        Characteristic {
            id: 97,
            kind: Some(characteristic::Kind::Value(value)),
        }
    }

    /// `base` points with `spent` of them spent: number 6 holds minus the spent ones, number 7 the same.
    fn usable(id: i32, base: i32, spent: i32) -> Characteristic {
        let usable = UsableCharacteristic {
            number_4: base,
            number_6: -spent,
            spent,
            ..UsableCharacteristic::default()
        };
        Characteristic {
            id,
            kind: Some(characteristic::Kind::Usable(usable)),
        }
    }

    /// The monster of `placed`, shown with 100 life, 6 AP and 3 MP.
    fn with_life() -> Vec<Message> {
        let mut monster = actor(-1, 1, 320, monster(98), SEEN);
        if let Some(stats) = (monster.information.as_mut())
            .and_then(|information| information.fighter.as_mut())
            .and_then(|fighter| fighter.stats.as_mut())
        {
            stats.characteristics = vec![detailed(0, 80), detailed(11, 20), usable(1, 6, 0), usable(23, 3, 0)];
        }
        let mut messages = placed();
        messages.push(shown(monster));
        messages
    }

    fn refreshed(characteristics: Vec<Characteristic>) -> Message {
        let stats = FightCharacteristics {
            visibility: SEEN,
            summoned: false,
            summoner_id: 0,
            characteristics,
        };
        Message::FightRefreshCharacterStatsEvent(FightRefreshCharacterStatsEvent {
            stats: Some(stats),
            fighter_id: -1,
        })
    }

    fn damage(loss: i32, permanent: i32) -> Message {
        let damage = FightLifeLost {
            permanent_loss: permanent,
            shield_loss: None,
            target_id: -1,
            loss,
        };
        action(ME, Action::LifeLost(damage))
    }

    fn points(messages: &[Message]) -> Option<Points> {
        fighter(&read(messages), -1).points
    }

    fn life(life: i64, max_life: i64, action_points: i64, movement_points: i64) -> Points {
        Points {
            life,
            max_life,
            action_points: Some(action_points),
            movement_points: Some(movement_points),
        }
    }

    #[test]
    fn a_fighters_life_and_points_come_with_it() {
        assert_eq!(points(&with_life()), Some(life(100, 100, 6, 3)));
        // A fighter shown without its characteristics has none read.
        assert_eq!(points(&placed()), None);
    }

    #[test]
    fn a_refresh_changes_what_it_holds_alone() {
        let mut messages = with_life();
        messages.push(refreshed(vec![usable(1, 6, 4)]));
        assert_eq!(points(&messages), Some(life(100, 100, 2, 3)));
    }

    #[test]
    fn damage_and_heals_change_the_life_never_above_its_max() {
        let mut messages = with_life();
        messages.push(damage(30, 0));
        assert_eq!(points(&messages), Some(life(70, 100, 6, 3)));
        messages.push(action(
            ME,
            Action::LifeGained(FightLifeGained {
                target_id: -1,
                amount: 50,
            }),
        ));
        assert_eq!(points(&messages), Some(life(100, 100, 6, 3)));
    }

    #[test]
    fn a_permanent_loss_lowers_the_max_life() {
        let mut messages = with_life();
        messages.push(damage(30, 10));
        assert_eq!(points(&messages), Some(life(70, 90, 6, 3)));
    }

    #[test]
    fn a_refresh_leaves_the_life_out() {
        // The server says each loss apart and the life no more (the C# version's measure).
        let mut messages = with_life();
        messages.extend([damage(30, 0), refreshed(vec![lost(-90), detailed(0, 10)])]);
        assert_eq!(points(&messages), Some(life(70, 100, 6, 3)));
    }

    #[test]
    fn the_life_lacking_is_read_as_a_fighter_is_shown() {
        let mut monster = actor(-1, 1, 320, monster(98), SEEN);
        if let Some(stats) = (monster.information.as_mut())
            .and_then(|information| information.fighter.as_mut())
            .and_then(|fighter| fighter.stats.as_mut())
        {
            stats.characteristics = vec![detailed(0, 80), detailed(11, 20), lost(-25)];
        }
        let mut messages = placed();
        messages.push(shown(monster));
        let unread = Points {
            action_points: None,
            movement_points: None,
            ..life(75, 100, 0, 0)
        };
        assert_eq!(points(&messages), Some(unread), "AP and MP never said are not 0");
    }

    #[test]
    fn a_loss_beyond_the_life_left_stops_at_0_and_another_fighters_is_its_own() {
        let mut messages = with_life();
        messages.push(damage(250, 0));
        assert_eq!(points(&messages), Some(life(0, 100, 6, 3)));
        let mut other = with_life();
        let lost = FightLifeLost {
            permanent_loss: 0,
            shield_loss: None,
            target_id: ME,
            loss: 30,
        };
        other.push(action(ME, Action::LifeLost(lost)));
        assert_eq!(points(&other), Some(life(100, 100, 6, 3)));
        // A fighter whose life was never read gets none from a loss.
        let mut unread = placed();
        unread.push(damage(30, 0));
        assert_eq!(points(&unread), None);
    }

    #[test]
    fn a_synchronization_keeps_the_life_the_actions_left() {
        let mut messages = with_life();
        messages.extend([
            damage(30, 0),
            Message::FightSynchronizeEvent(FightSynchronizeEvent {
                fighters: vec![actor(-1, 1, 320, monster(98), SEEN)],
            }),
        ]);
        let synchronized = points(&messages).unwrap_or_else(|| panic!("no points"));
        assert_eq!((synchronized.life, synchronized.max_life), (70, 100));
    }
}

mod casts {
    use super::*;
    use crate::fight::{Cast, Refusal};
    use crate::protocol::game::{
        FightCast, FightCastSpell, GameActionFightCastRequest, TextInformationEvent, fight_cast,
    };

    /// The fight placed, at round 2, `playing`'s turn begun.
    fn playing(playing: i64) -> Vec<Message> {
        let mut messages = placed();
        messages.push(Message::FightTurnEvent(FightTurnEvent {
            duration: 300,
            fighter_id: playing,
            round: 2,
        }));
        messages
    }

    fn ask(spell: i32, cell: i32) -> Message {
        Message::GameActionFightCastRequest(GameActionFightCastRequest {
            spell_id: spell,
            cell_id: cell,
        })
    }

    fn cast(caster: i64, spell: Option<i32>, cell: i32, target: i64) -> Message {
        action(
            caster,
            Action::Cast(FightCast {
                kind: spell.map(|spell_id| {
                    fight_cast::Kind::Spell(FightCastSpell {
                        level_id: 900,
                        spell_id,
                    })
                }),
                cell_id: cell,
                target_id: target,
                critical: 1,
            }),
        )
    }

    fn text(kind: i32, id: i32) -> Message {
        Message::TextInformationEvent(TextInformationEvent {
            text_id: id,
            r#type: kind,
            parameters: Vec::new(),
        })
    }

    fn view(messages: &[Message]) -> Fight {
        read(messages).view().unwrap_or_else(|| panic!("no fight"))
    }

    #[test]
    fn every_cast_is_read_with_its_spell_cell_target_and_round() {
        let mut messages = playing(ME);
        messages.extend([cast(ME, Some(161), 320, -1), cast(-1, None, 300, 0)]);
        if let Some(Message::GameActionFightEvent(GameActionFightEvent {
            action: Some(Action::Cast(normal)),
            ..
        })) = messages.last_mut()
        {
            normal.critical = 0;
        }
        let fight = view(&messages);
        assert_eq!(
            fight.casts,
            [
                Cast {
                    caster: ME,
                    spell: Some((161, 900)),
                    cell: 320,
                    target: Some(-1),
                    critical: true,
                    turn: 2,
                },
                Cast {
                    caster: -1,
                    spell: None,
                    cell: 300,
                    target: None,
                    critical: false,
                    turn: 2,
                },
            ]
        );
    }

    #[test]
    fn an_error_text_answering_a_cast_asked_refuses_it() {
        let mut messages = playing(ME);
        messages.extend([ask(0, 320), text(1, 372)]);
        let refusal = Refusal {
            caster: ME,
            spell: 0,
            cell: 320,
            text: 372,
            turn: 2,
        };
        assert_eq!(view(&messages).refusals, [refusal]);
        // A summon of the character's asks and is refused under its own id; another fighter's turn refuses nothing.
        let mut summon = actor(-5, 0, 301, monster(3), SEEN);
        if let Some(stats) = summon
            .information
            .as_mut()
            .and_then(|information| information.fighter.as_mut())
            .and_then(|fighter| fighter.stats.as_mut())
        {
            stats.summoned = true;
            stats.summoner_id = ME;
        }
        let mut summoned = placed();
        summoned.extend([
            shown(summon),
            Message::FightTurnEvent(FightTurnEvent {
                duration: 300,
                fighter_id: -5,
                round: 2,
            }),
            ask(161, 300),
            text(1, 182),
        ]);
        assert_eq!(view(&summoned).refusals[0].caster, -5);
        let mut theirs = playing(-1);
        theirs.extend([ask(161, 300), text(1, 182)]);
        assert_eq!(view(&theirs).refusals, []);
    }

    #[test]
    fn a_text_refuses_nothing_once_the_cast_is_answered_or_unasked() {
        let mut messages = playing(ME);
        messages.extend([
            text(1, 15),
            ask(161, 320),
            cast(ME, Some(161), 320, -1),
            text(1, 276),
            ask(161, 320),
            text(0, 95),
        ]);
        assert_eq!(view(&messages).refusals, [], "an information is no refusal");
        // Another fighter's cast answers nothing the playing fighter asked.
        let mut other = playing(ME);
        other.extend([ask(161, 320), cast(-1, Some(3), 300, ME), text(1, 170)]);
        assert_eq!(view(&other).refusals.len(), 1);
    }

    #[test]
    fn a_cast_asked_is_not_refused_after_its_turn_ended() {
        // Another fighter's turn end leaves the turn playing, but no answer is owed past it.
        for end in [
            Message::FightTurnEndEvent(FightTurnEndEvent { fighter_id: -1 }),
            Message::FightTurnEvent(FightTurnEvent {
                duration: 300,
                fighter_id: -1,
                round: 2,
            }),
        ] {
            let mut messages = playing(ME);
            messages.extend([ask(161, 320), end, text(1, 170)]);
            assert_eq!(view(&messages).refusals, []);
        }
    }
}

mod cooldowns {
    use super::*;
    use crate::fight::Cooldown;
    use crate::protocol::game::{FightSpellCooldown, RefreshCooldownEvent};

    fn refreshed(fighter: i64, said: &[(i32, i32)]) -> Message {
        Message::RefreshCooldownEvent(RefreshCooldownEvent {
            fighter_id: fighter,
            cooldowns: (said.iter())
                .map(|&(spell_id, rounds)| FightSpellCooldown { rounds, spell_id })
                .collect(),
        })
    }

    fn cooldowns(messages: &[Message], id: i64) -> Vec<(i32, i32)> {
        let fighter = fighter(&read(messages), id);
        fighter
            .cooldowns
            .iter()
            .map(|&Cooldown { spell, rounds }| (spell, rounds))
            .collect()
    }

    #[test]
    fn a_refresh_sets_the_spells_it_names_and_keeps_the_others() {
        let mut messages = placed();
        messages.extend([refreshed(ME, &[(161, 2), (3, 1)]), refreshed(ME, &[(161, 1)])]);
        assert_eq!(cooldowns(&messages, ME), [(3, 1), (161, 1)]);
        // Two refreshes of one spell each, as a Zobal's mask sends them, keep both (D480); an empty one changes
        // nothing.
        messages.extend([refreshed(ME, &[(7, 3)]), refreshed(ME, &[(9, 2)]), refreshed(ME, &[])]);
        assert_eq!(cooldowns(&messages, ME), [(3, 1), (7, 3), (9, 2), (161, 1)]);
    }

    #[test]
    fn a_spell_named_twice_takes_its_last_count_and_each_fighter_has_its_own() {
        let mut messages = placed();
        messages.extend([refreshed(-1, &[(5, 3), (5, 0)]), refreshed(-9, &[(5, 2)])]);
        assert_eq!(cooldowns(&messages, -1), [(5, 0)]);
        assert_eq!(cooldowns(&messages, ME), []);
    }

    #[test]
    fn a_synchronization_keeps_the_cooldowns() {
        let mut messages = placed();
        messages.extend([
            refreshed(-1, &[(5, 3)]),
            Message::FightSynchronizeEvent(FightSynchronizeEvent {
                fighters: vec![
                    actor(ME, 0, 300, character(9, 42), SEEN),
                    actor(-1, 1, 320, monster(98), SEEN),
                ],
            }),
        ]);
        assert_eq!(cooldowns(&messages, -1), [(5, 3)]);
        // A summon sent again keeps them too.
        let mut summoned = placed();
        summoned.extend([summons(0, SEEN, true), refreshed(-5, &[(8, 2)]), summons(0, SEEN, true)]);
        assert_eq!(cooldowns(&summoned, -5), [(8, 2)]);
    }
}

mod buffs {
    use super::*;
    use crate::fight::{Buff, BuffKind, Moment};
    use crate::protocol::game::{
        FightBuff, FightBuffEndEvent, FightBuffGiven, FightBuffRemoval, FightBuffsRemoval, FightEffectsEvent,
        FightMoment, fight_buff_removal,
    };

    /// A buff of `spell` given by `ME` to `target` under `uid`, of `kind`, ending at round 3 or, `None`, never.
    fn given(target: i64, uid: i32, spell: i32, kind: i32, end: Option<i32>) -> Message {
        Message::FightEffectsEvent(FightEffectsEvent {
            given: Some(FightBuffGiven {
                buff: Some(FightBuff {
                    parameter: 42,
                    end: Some(FightMoment {
                        turn: 1,
                        round: end.unwrap_or(-1),
                    }),
                    uid,
                    effect_uid: 900,
                    target_id: target,
                    value: -2,
                    kind,
                    grade: 4,
                    spell_id: spell,
                }),
                action_id: 950,
                source_id: ME,
            }),
        })
    }

    fn uids(messages: &[Message], id: i64) -> Vec<i32> {
        fighter(&read(messages), id).buffs.iter().map(|buff| buff.uid).collect()
    }

    #[test]
    fn a_buff_is_read_with_what_gave_it_and_when_it_ends() {
        let mut messages = placed();
        messages.extend([given(-1, 1, 161, 2, Some(3)), given(-1, 2, 161, 9, None)]);
        let fighter = fighter(&read(&messages), -1);
        assert_eq!(
            fighter.buffs[0],
            Buff {
                uid: 1,
                kind: BuffKind::State,
                action: 950,
                spell: 161,
                grade: 4,
                effect: 900,
                value: -2,
                parameter: 42,
                source: ME,
                ends: Some(Moment { round: 3, place: 1 }),
            }
        );
        assert_eq!(
            (fighter.buffs[1].kind, fighter.buffs[1].ends),
            (BuffKind::Other(9), None)
        );
        assert_eq!(fighter.states().collect::<Vec<_>>(), [42]);
    }

    #[test]
    fn a_buff_given_again_under_its_uid_replaces_it() {
        let mut messages = placed();
        messages.extend([given(-1, 1, 161, 0, None), given(-1, 1, 3, 0, None)]);
        let fighter = fighter(&read(&messages), -1);
        assert_eq!((fighter.buffs.len(), fighter.buffs[0].spell), (1, 3));
    }

    #[test]
    fn a_buff_goes_as_the_server_ends_or_removes_it() {
        let mut messages = placed();
        messages.extend([
            given(-1, 1, 161, 0, None),
            given(-1, 2, 161, 0, None),
            given(-1, 3, 7, 0, None),
            given(ME, 1, 7, 0, None),
            Message::FightBuffEndEvent(FightBuffEndEvent { uid: 1, target_id: -1 }),
            action(
                ME,
                Action::BuffRemoval(FightBuffRemoval {
                    kind: Some(fight_buff_removal::Kind::Uid(3)),
                    target_id: -1,
                }),
            ),
        ]);
        assert_eq!(uids(&messages, -1), [2]);
        assert_eq!(uids(&messages, ME), [1], "a uid is its fighter's");
    }

    #[test]
    fn a_removal_of_a_spell_takes_its_buffs_and_a_dispel_waits_for_the_servers_ends() {
        let removal = |spell_id: i32| {
            action(
                ME,
                Action::BuffsRemoval(FightBuffsRemoval {
                    spell_id,
                    all: spell_id == 0,
                    target_id: -1,
                }),
            )
        };
        let mut messages = placed();
        messages.extend([given(-1, 1, 161, 0, None), given(-1, 2, 7, 0, None), removal(161)]);
        assert_eq!(uids(&messages, -1), [2]);
        // A buff of no spell named stays through a dispel: its end is the server's.
        messages.extend([given(-1, 3, 0, 0, None), removal(0)]);
        assert_eq!(uids(&messages, -1), [2, 3]);
    }

    #[test]
    fn no_buff_goes_on_the_readings_own_as_its_time_passes_its_fighter_is_thrown_or_dies() {
        let mut messages = placed();
        messages.extend([
            given(-1, 1, 161, 0, Some(1)),
            Message::FightTurnEvent(FightTurnEvent {
                duration: 300,
                fighter_id: -1,
                round: 4,
            }),
            action(
                ME,
                Action::Throw(FightThrow {
                    target_id: -1,
                    cell_id: 301,
                }),
            ),
            action(ME, Action::Death(FightDeath { target_id: -1 })),
        ]);
        assert_eq!(uids(&messages, -1), [1]);
    }

    #[test]
    fn a_synchronization_and_a_summon_sent_again_keep_the_buffs() {
        let mut messages = placed();
        messages.extend([
            given(-1, 1, 161, 0, None),
            Message::FightSynchronizeEvent(FightSynchronizeEvent {
                fighters: vec![
                    actor(ME, 0, 300, character(9, 42), SEEN),
                    actor(-1, 1, 320, monster(98), SEEN),
                ],
            }),
            summons(0, SEEN, true),
            given(-5, 4, 7, 0, None),
            summons(0, SEEN, true),
        ]);
        assert_eq!(uids(&messages, -1), [1]);
        assert_eq!(uids(&messages, -5), [4]);
    }
}

mod marks {
    use super::*;
    use crate::fight::{Mark, MarkKind, Moment, Team};
    use crate::protocol::game::{
        FightMark, FightMarkRemoved, FightMarkSet, FightMarkStruck, FightMarkedCell, FightMoment,
    };

    /// A mark `id` of `kind` set by `author` of `team` with its centre on `impact`, its cells 320 and 321 (and one off
    /// the map, which the reading drops).
    fn set(id: i32, kind: i32, author: i64, team: i32, impact: i32) -> Message {
        action(
            author,
            Action::MarkSet(FightMarkSet {
                mark: Some(FightMark {
                    team,
                    impact_cell: impact,
                    r#type: kind,
                    author_id: author,
                    cells: [320, 321, -1].map(|cell_id| FightMarkedCell { cell_id }).to_vec(),
                    spell_id: 476,
                    grade: 3,
                    cast_spell_id: if kind == 2 { 0 } else { 477 },
                    end: Some(FightMoment { turn: 1, round: 4 }),
                    mark_id: id,
                }),
            }),
        )
    }

    fn marks(messages: &[Message]) -> Vec<Mark> {
        read(messages).view().unwrap_or_else(|| panic!("no fight")).marks
    }

    #[test]
    fn a_mark_is_read_with_its_kind_side_cells_spells_and_end() {
        let mut messages = placed();
        messages.extend([
            set(1, 0, -1, 1, 320),
            set(2, 4, ME, 0, 300),
            set(3, 2, ME, 0, 300),
            set(4, 9, -1, 1, 320),
        ]);
        let read = marks(&messages);
        assert_eq!(
            read[0],
            Mark {
                id: 1,
                kind: MarkKind::Glyph,
                author: -1,
                team: Some(Team::Theirs),
                centre: Some(320),
                cells: vec![320, 321],
                spell: 476,
                casts: Some((477, 3)),
                ends: Some(Moment { round: 4, place: 1 }),
            }
        );
        assert_eq!((read[1].kind, read[1].team), (MarkKind::Rune, Some(Team::Mine)));
        assert_eq!(
            (read[2].kind, read[2].casts),
            (MarkKind::Wall, None),
            "a wall casts the wall's spell"
        );
        assert_eq!(read[3].kind, MarkKind::Other(9));
    }

    #[test]
    fn a_trap_its_enemies_do_not_see_has_no_centre() {
        let mut messages = placed();
        messages.push(set(1, 1, -1, 1, -1));
        assert_eq!(marks(&messages)[0].centre, None);
    }

    #[test]
    fn a_mark_set_again_replaces_it_and_goes_as_the_server_takes_it_back() {
        let mut messages = placed();
        messages.extend([
            set(1, 0, -1, 1, 320),
            set(2, 0, -1, 1, 320),
            set(1, 3, ME, 0, 300),
            action(
                -1,
                Action::MarkStruck(FightMarkStruck {
                    impact_cell: 320,
                    mark_id: 2,
                    fighter_id: ME,
                }),
            ),
        ]);
        let ids = |messages: &[Message]| {
            marks(messages)
                .iter()
                .map(|mark| (mark.id, mark.kind))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            ids(&messages),
            [(2, MarkKind::Glyph), (1, MarkKind::Portal)],
            "a strike takes none back"
        );
        messages.push(action(-1, Action::MarkRemoved(FightMarkRemoved { mark_id: 2 })));
        assert_eq!(ids(&messages), [(1, MarkKind::Portal)]);
    }

    #[test]
    fn no_mark_goes_on_the_readings_own_as_its_time_passes() {
        let mut messages = placed();
        messages.extend([
            set(1, 0, -1, 1, 320),
            Message::FightTurnEvent(FightTurnEvent {
                duration: 300,
                fighter_id: -1,
                round: 6,
            }),
        ]);
        assert_eq!(marks(&messages).len(), 1);
    }
}
