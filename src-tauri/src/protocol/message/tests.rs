//! Each message of the live view decoded from bytes written by hand, field by field, as the client writes them (field
//! numbers as `src-tauri/protocol/game/` declares them, checked by hand against 3.7.13.17's schema).

use super::*;
use crate::protocol::game::characteristic::Kind;
use crate::protocol::game::roleplay_actor::Kind as Roleplay;
use crate::relay::wire::{self, Field, Value};

fn message(fields: &[Field<'_>]) -> Vec<u8> {
    let mut out = Vec::new();
    wire::encode(fields, &mut out);
    out
}

fn varint(number: u32, value: i64) -> Field<'static> {
    Field {
        number,
        // A negative `int32` or `int64` is written as its 64-bit two's complement, as protobuf does.
        value: Value::Varint(value.cast_unsigned()),
    }
}

fn bytes(number: u32, value: &[u8]) -> Field<'_> {
    Field {
        number,
        value: Value::Bytes(value),
    }
}

fn packed(values: &[u64]) -> Vec<u8> {
    let mut out = Vec::new();
    for &value in values {
        wire::write_varint(value, &mut out);
    }
    out
}

fn decoded(readable: &str, bytes: &[u8]) -> Message {
    match Message::decode(readable, bytes) {
        Some(Ok(message)) => message,
        other => panic!("{readable}: {other:?}"),
    }
}

#[test]
fn reads_the_current_map_and_its_request() {
    let body = message(&[varint(1, 153_092_354)]);

    assert_eq!(
        decoded("MapCurrentEvent", &body),
        Message::MapCurrentEvent(game::MapCurrentEvent { map_id: 153_092_354 })
    );
    assert_eq!(
        decoded("MapInformationRequest", &body),
        Message::MapInformationRequest(game::MapInformationRequest { map_id: 153_092_354 })
    );
}

#[test]
fn reads_what_is_on_the_map_and_drops_what_it_does_not_declare() {
    let stated = message(&[varint(2, 1), varint(3, 465_210), varint(4, 287), varint(5, 2)]);
    let disposition = message(&[varint(3, 300), varint(4, 3)]);
    let actor = message(&[varint(1, -20), bytes(2, &disposition), bytes(3, b"\x0a\x00")]);
    let skill = message(&[varint(1, 7), varint(3, 45)]);
    let disabled = message(&[varint(1, 8), varint(3, 46)]);
    let interactive = message(&[
        varint(2, 1),
        bytes(3, &disabled),
        varint(4, 82),
        bytes(5, &skill),
        varint(6, 465_210),
    ]);
    let body = message(&[
        bytes(2, &stated),
        bytes(3, &actor),
        bytes(7, &interactive),
        varint(10, 153_092_354),
        varint(12, 450),
        varint(13, 1),
    ]);

    let Message::MapInformationEvent(map) = decoded("MapInformationEvent", &body) else {
        panic!("not the map's information");
    };

    assert_eq!((map.map_id, map.sub_area_id), (153_092_354, 450));
    assert_eq!(
        map.stated_elements,
        [game::StatedElement {
            on_current_map: true,
            element_id: 465_210,
            cell_id: 287,
            state: 2
        }]
    );
    assert_eq!(map.actors.len(), 1);
    assert_eq!(map.actors[0].id, -20);
    assert_eq!(
        map.actors[0].disposition,
        Some(game::ActorDisposition {
            cell_id: Some(300),
            direction: 3
        })
    );
    let element = &map.interactive_elements[0];
    assert_eq!(
        (element.on_current_map, element.interactive_id, element.element_id),
        (true, 82, 465_210)
    );
    assert_eq!(
        element.disabled_skills,
        [game::InteractiveSkill {
            instance_id: 8,
            skill_id: 46
        }]
    );
    assert_eq!(
        map.interactive_elements[0].enabled_skills,
        [game::InteractiveSkill {
            instance_id: 7,
            skill_id: 45
        }]
    );
    // Field 13, which our `.proto` lacks, is not encoded back: the frame is "read", not "understood".
    assert!(decoded("MapInformationEvent", &body).encode().len() < body.len());
}

#[test]
fn reads_the_character_chosen() {
    // Fields 1 to 3 are a oneof our `.proto` lacks: the client sends one of them before the sex.
    let appearance = message(&[bytes(1, b""), varint(4, 1)]);
    let look = message(&[bytes(1, &appearance), varint(3, 9)]);
    let basics = message(&[varint(3, 200), bytes(5, &look), bytes(6, b"Lyra")]);
    let character = message(&[varint(3, 1_234_567), bytes(4, &basics)]);
    let success = message(&[bytes(1, &character)]);
    let body = message(&[bytes(1, &success)]);

    let Message::CharacterSelectionEvent(selection) = decoded("CharacterSelectionEvent", &body) else {
        panic!("not the selection");
    };

    let Some(game::character_selection_event::Result::Success(success)) = selection.result else {
        panic!("not a success: {selection:?}");
    };
    let character = success.character.unwrap_or_default();
    let basics = character.basics.unwrap_or_default();
    assert_eq!(character.id, 1_234_567);
    assert_eq!((basics.level, basics.name.as_str()), (Some(200), "Lyra"));
    let look = basics.look.unwrap_or_default();
    assert_eq!(look.breed_id, 9);
    assert_eq!(
        look.appearance.map(|appearance| appearance.sex()),
        Some(game::character_appearance::Sex::Female)
    );
    // The appearance's field 1 is not encoded back: the frame is "read", not "understood".
    assert!(decoded("CharacterSelectionEvent", &body).encode().len() < body.len());
}

#[test]
fn reads_what_each_actor_is() {
    let named = message(&[bytes(5, b"Lyra")]);
    let npc = message(&[varint(7, 2876)]);
    let monster = |id: i64, level: i64| message(&[varint(2, 3), varint(4, level), varint(5, id)]);
    let (main, other) = (monster(489, 52), monster(101, 34));
    let group = message(&[bytes(3, &other), bytes(4, &main)]);
    let monsters = message(&[bytes(6, &group)]);
    let actor = |member: u32, kind: &[u8]| {
        let roleplay = message(&[bytes(member, kind)]);
        let information = message(&[bytes(1, &roleplay)]);
        message(&[varint(1, -20), bytes(3, &information)])
    };
    // Member 6, which our `.proto` does not declare, as a tax collector would be.
    let body = message(&[
        bytes(1, &actor(3, &named)),
        bytes(1, &actor(4, &npc)),
        bytes(1, &actor(5, &monsters)),
        bytes(1, &actor(6, &[])),
    ]);

    let Message::MapActorShownEvent(shown) = decoded("MapActorShownEvent", &body) else {
        panic!("not the actors shown");
    };

    let kinds: Vec<_> = shown
        .actors
        .into_iter()
        .map(|actor| actor.information.and_then(|information| information.roleplay?.kind))
        .collect();
    let monster = |monster_id, level| game::Monster {
        grade: 3,
        level,
        monster_id,
    };
    assert_eq!(
        kinds,
        [
            Some(Roleplay::Named(game::NamedActor { name: "Lyra".into() })),
            Some(Roleplay::Npc(game::NpcActor { npc_id: 2876 })),
            Some(Roleplay::MonsterGroup(game::MonsterGroupActor {
                monsters: Some(game::MonsterGroup {
                    others: vec![monster(101, 34)],
                    main: Some(monster(489, 52)),
                })
            })),
            None,
        ]
    );
}

#[test]
fn reads_a_level_gained() {
    assert_eq!(
        decoded("CharacterLevelUpEvent", &message(&[varint(1, 88), varint(2, 1)])),
        Message::CharacterLevelUpEvent(game::CharacterLevelUpEvent { level: 88 })
    );
    // Field 2, which our `.proto` does not declare, is dropped.
    assert_eq!(
        decoded("CharacterLevelUpEvent", &message(&[varint(2, 88)])),
        Message::CharacterLevelUpEvent(game::CharacterLevelUpEvent { level: 0 })
    );
}

#[test]
fn reads_each_fighters_result_at_a_fights_end() {
    let result = |outcome, id| message(&[varint(1, outcome), bytes(2, &message(&[varint(1, 7), varint(5, id)]))]);
    let (lost, won) = (result(0, -42), result(2, 1_234_567));
    let end = message(&[
        varint(1, 60),
        bytes(4, &lost),
        bytes(4, &won),
        varint(5, -1),
        varint(8, 49_114),
    ]);
    let fighter = |id| Some(game::FightResultFighter { id });
    assert_eq!(
        decoded("FightEndEvent", &end),
        Message::FightEndEvent(game::FightEndEvent {
            results: vec![
                game::FightResult {
                    outcome: 0,
                    fighter: fighter(-42),
                },
                game::FightResult {
                    outcome: 2,
                    fighter: fighter(1_234_567),
                },
            ],
        })
    );
    // An outcome never seen is kept as its number, not read as a loss.
    let Message::FightEndEvent(unseen) = decoded("FightEndEvent", &message(&[bytes(4, &result(3, 5))])) else {
        panic!("not a fight's end")
    };
    assert_eq!(unseen.results[0].outcome, 3);
}

#[test]
fn reads_the_kamas() {
    assert_eq!(
        decoded("KamasUpdateEvent", &message(&[varint(2, 145_320)])),
        Message::KamasUpdateEvent(game::KamasUpdateEvent { kamas: 145_320 })
    );
    // Field 1, a map of the schema, is not declared: kamas written there are not read as such.
    assert_eq!(
        decoded("KamasUpdateEvent", &message(&[bytes(1, &[])])),
        Message::KamasUpdateEvent(game::KamasUpdateEvent { kamas: 0 })
    );
}

#[test]
fn reads_the_kamas_and_the_experience_with_the_characteristics() {
    let body = message(&[bytes(
        1,
        &message(&[varint(2, 1_200), varint(6, 145_320), varint(8, 800), varint(11, 1_000)]),
    )]);

    let Message::CharacterStatsEvent(event) = decoded("CharacterStatsEvent", &body) else {
        panic!("not the characteristics");
    };

    let stats = event.stats.unwrap_or_default();
    assert_eq!(
        (
            stats.kamas,
            stats.level_experience,
            stats.experience,
            stats.next_level_experience
        ),
        (145_320, 800, 1_000, 1_200)
    );
}

#[test]
fn reads_a_characteristic_of_each_kind() {
    let value = message(&[varint(1, 5), varint(2, 55)]);
    let usable = message(&[
        varint(1, 11),
        varint(2, 12),
        varint(3, 13),
        varint(4, 6),
        varint(5, 15),
        varint(6, -1),
        varint(7, 3),
    ]);
    let detailed = message(&[
        varint(1, 21),
        varint(2, 22),
        varint(3, 23),
        varint(4, 24),
        varint(5, 40),
        varint(6, 2),
        varint(7, 1_000),
    ]);
    let characteristics = [
        message(&[varint(2, 0), bytes(3, &value)]),
        message(&[bytes(1, &usable), varint(2, 1)]),
        message(&[varint(2, 2), bytes(5, &detailed)]),
    ];
    let stats: Vec<Field<'_>> = characteristics.iter().map(|one| bytes(1, one)).collect();
    let stats = message(&stats);
    let body = message(&[bytes(1, &stats)]);

    let Message::CharacterStatsEvent(event) = decoded("CharacterStatsEvent", &body) else {
        panic!("not the characteristics");
    };

    let kinds: Vec<_> = event
        .stats
        .unwrap_or_default()
        .characteristics
        .into_iter()
        .map(|characteristic| (characteristic.id, characteristic.kind))
        .collect();
    assert_eq!(
        kinds,
        [
            (
                0,
                Some(Kind::Value(game::CharacteristicValue { number_1: 5, total: 55 }))
            ),
            (
                1,
                Some(Kind::Usable(game::UsableCharacteristic {
                    number_1: 11,
                    number_2: 12,
                    number_3: 13,
                    number_4: 6,
                    number_5: 15,
                    number_6: -1,
                    spent: 3,
                }))
            ),
            (
                2,
                // Field 6, an enum of the schema, is not a number: it is dropped.
                Some(Kind::Detailed(game::DetailedCharacteristic {
                    number_1: 21,
                    number_2: 22,
                    number_3: 23,
                    number_4: 24,
                    number_5: 40,
                    number_7: 1_000,
                }))
            ),
        ]
    );
}

#[test]
fn prost_writes_a_oneof_where_its_first_field_would_be() {
    let value = message(&[varint(2, 55)]);
    // As the client writes it, in number order: the id (2), then the oneof's member, the value (3).
    let characteristic = message(&[varint(2, 6), bytes(3, &value)]);
    let body = message(&[bytes(1, &message(&[bytes(1, &characteristic)]))]);

    let encoded = decoded("CharacterStatsEvent", &body).encode();

    // prost writes the oneof `kind` (fields 1, 3 and 5) at field 1's place, before the id: the four outcomes compare
    // fields in number order, not the bytes.
    let reordered = message(&[bytes(3, &value), varint(2, 6)]);
    assert_eq!(encoded, message(&[bytes(1, &message(&[bytes(1, &reordered)]))]));
}

#[test]
fn the_declared_fields_encode_back_to_their_own_bytes() {
    let cells = packed(&[287, 301, 315]);
    let stated = message(&[varint(3, 465_210), varint(5, 3)]);
    let interactive = message(&[varint(4, 82), varint(6, 465_210)]);
    let actor = message(&[varint(1, 1_234_567)]);
    let npc = message(&[bytes(1, &message(&[bytes(4, &message(&[varint(7, 2876)]))]))]);
    let npc_actor = message(&[varint(1, -20), bytes(3, &npc)]);
    // Each body holds only fields our `.proto` declares: one read with another number or kind would not come back.
    for (readable, body) in [
        ("ContextCreationEvent", message(&[varint(1, 1)])),
        ("ContextDestroyEvent", Vec::new()),
        ("MapActorShownEvent", message(&[bytes(1, &actor)])),
        ("MapActorRemovedEvent", message(&[varint(1, -20)])),
        ("MapMovementEvent", message(&[bytes(1, &cells), varint(4, 1_234_567)])),
        ("StatedElementUpdatedEvent", message(&[bytes(1, &stated)])),
        ("InteractiveElementUpdatedEvent", message(&[bytes(1, &interactive)])),
        ("LifeRegenStartEvent", message(&[varint(1, 20)])),
        (
            "LifeRegenEndEvent",
            message(&[varint(1, 5_000), varint(3, 4_200), varint(4, 0)]),
        ),
        ("InventoryWeightEvent", message(&[varint(1, 1_200), varint(2, 3_000)])),
        ("CharacterLevelUpEvent", message(&[varint(1, 88)])),
        ("KamasUpdateEvent", message(&[varint(2, 145_320)])),
        ("MapActorShownEvent", message(&[bytes(1, &npc_actor)])),
    ] {
        assert_eq!(decoded(readable, &body).encode(), body, "{readable}");
    }
}

#[test]
fn a_field_of_another_number_does_not_come_back() {
    // The weight's fields are 1 and 2: a third is dropped.
    let body = message(&[varint(1, 1_200), varint(3, 3_000)]);

    assert_eq!(
        decoded("InventoryWeightEvent", &body),
        Message::InventoryWeightEvent(game::InventoryWeightEvent {
            weight: 1_200,
            max_weight: 0
        })
    );
    assert_ne!(decoded("InventoryWeightEvent", &body).encode(), body);
}

#[test]
fn reads_a_failed_selection() {
    let body = message(&[bytes(2, &[])]);

    assert_eq!(
        decoded("CharacterSelectionEvent", &body),
        Message::CharacterSelectionEvent(game::CharacterSelectionEvent {
            result: Some(game::character_selection_event::Result::Failure(
                game::character_selection_event::Failure {}
            )),
        })
    );
}

#[test]
fn a_name_no_message_bears_decodes_nothing() {
    assert!(Message::decode("MapCurrentEvents", &[]).is_none());
    assert!(Message::decode("jow", &[]).is_none());
}

#[test]
fn bytes_that_are_not_the_message_do_not_decode() {
    let truncated = message(&[varint(1, 153_092_354)]);
    for (readable, body) in [
        ("MapCurrentEvent", &truncated[..truncated.len() - 1]),
        // Field 1 written as bytes where the message declares a varint.
        ("MapCurrentEvent", &message(&[bytes(1, b"x")])[..]),
        ("MapInformationEvent", &message(&[bytes(3, &[0xff])])[..]),
    ] {
        assert!(
            matches!(Message::decode(readable, body), Some(Err(_))),
            "{readable}: {body:?}"
        );
    }
}

#[test]
fn lists_a_messages_fields_without_its_name_nested_ones_indented() {
    let text = "MapActorShownEvent {\n    actor: Some(\n        Actor {\n            id: 7,\n        },\n    ),\n    cell: 150,\n}";

    assert_eq!(
        fields_of(text),
        [
            "actor: Some(",
            "    Actor {",
            "        id: 7",
            "    }",
            ")",
            "cell: 150"
        ]
    );
}

#[test]
fn a_message_without_fields_lists_none() {
    assert_eq!(fields_of("LifeRegenEndEvent"), Vec::<String>::new());
    assert_eq!(fields_of("LifeRegenEndEvent {\n}"), Vec::<String>::new());
}

#[test]
fn reads_a_walk_its_refusal_its_stop_and_a_map_change() {
    let turning = packed(&[300, 4096 + 302, 4096 + 316]);
    let walk = message(&[bytes(1, &turning), varint(2, 191_106_048)]);
    let refused = message(&[varint(2, 13), varint(3, -2)]);
    let stop = message(&[varint(1, 302)]);
    let change = message(&[varint(1, 1), varint(2, 191_106_050)]);
    let confirm = message(&[]);

    assert_eq!(
        decoded("MapMovementRequest", &walk),
        Message::MapMovementRequest(game::MapMovementRequest {
            key_movements: vec![300, 4096 + 302, 4096 + 316],
            map_id: 191_106_048,
            flag_3: false,
        })
    );
    assert_eq!(
        decoded("MapMovementRefusedEvent", &refused),
        Message::MapMovementRefusedEvent(game::MapMovementRefusedEvent { x: 13, y: -2 })
    );
    assert_eq!(
        decoded("MapMovementCancelRequest", &stop),
        Message::MapMovementCancelRequest(game::MapMovementCancelRequest { cell_id: 302 })
    );
    assert_eq!(
        decoded("MapChangeRequest", &change),
        Message::MapChangeRequest(game::MapChangeRequest {
            flag_1: true,
            map_id: 191_106_050,
        })
    );
    assert_eq!(
        decoded("MapMovementConfirmRequest", &confirm),
        Message::MapMovementConfirmRequest(game::MapMovementConfirmRequest::default())
    );
    assert_eq!(
        decoded("MapMovementConfirmResponse", &confirm),
        Message::MapMovementConfirmResponse(game::MapMovementConfirmResponse {})
    );
}

#[test]
fn a_refusal_s_text_and_fourth_field_are_left_out() {
    let refused = message(&[bytes(1, b"text"), varint(2, 13), varint(3, -2), varint(4, 7)]);

    let decoded = decoded("MapMovementRefusedEvent", &refused);

    assert_eq!(
        decoded,
        Message::MapMovementRefusedEvent(game::MapMovementRefusedEvent { x: 13, y: -2 })
    );
    assert_ne!(decoded.encode(), refused, "fields 1 and 4 came back");
}

#[test]
fn reads_the_fights_frame() {
    // A monster and a character fighting, as a synchronization holds them.
    let monster = message(&[varint(1, 3), varint(2, 12), varint(3, 98)]);
    let stats = message(&[varint(1, 2), varint(2, 1), varint(3, 7)]);
    let spawn = message(&[varint(1, 1), varint(2, 1)]);
    let fighter = message(&[
        bytes(6, &message(&[bytes(3, &monster)])),
        bytes(7, &stats),
        bytes(8, &spawn),
    ]);
    let disposition = message(&[varint(3, 320)]);
    let summon = message(&[
        varint(1, -1),
        bytes(2, &disposition),
        bytes(3, &message(&[bytes(4, &fighter)])),
    ]);
    let character = message(&[bytes(1, &message(&[varint(2, 9), varint(6, 42)]))]);
    let named = message(&[bytes(5, &character), bytes(8, &message(&[varint(1, 1)]))]);
    let me = message(&[varint(1, 7), bytes(3, &message(&[bytes(4, &named)]))]);
    let synchronized = message(&[bytes(1, &summon), bytes(1, &me)]);
    let Message::FightSynchronizeEvent(read) = decoded("FightSynchronizeEvent", &synchronized) else {
        panic!("not a synchronization")
    };
    // The round trip below checks every number; this checks a member of the fighter's oneof lands where it should.
    let summoned = read.fighters[0]
        .information
        .clone()
        .and_then(|information| information.fighter);
    assert_eq!(
        summoned
            .clone()
            .and_then(|fighter| fighter.stats)
            .map(|stats| stats.summoner_id),
        Some(7)
    );
    assert!(matches!(
        summoned.and_then(|fighter| fighter.kind),
        Some(game::fight_fighter::Kind::Ai(game::AiFighter {
            monster: Some(game::MonsterFighter { monster_id: 98, .. })
        }))
    ));

    let companion = message(&[
        varint(1, -3),
        bytes(
            3,
            &message(&[bytes(4, &message(&[bytes(11, &message(&[varint(2, 7)]))]))]),
        ),
    ]);
    let cells = message(&[bytes(1, &packed(&[300, 314])), bytes(2, &packed(&[320]))]);
    let entry = message(&[bytes(2, &message(&[varint(1, -1), varint(2, 1)]))]);
    // Each body holds only fields our `.proto` declares: one read with another number or kind would not come back.
    for (readable, body) in [
        ("FightSynchronizeEvent", synchronized.clone()),
        ("FightFighterShowEvent", message(&[bytes(1, &companion)])),
        (
            "FightStartingEvent",
            message(&[varint(1, 7), varint(4, -20), varint(7, 41)]),
        ),
        (
            "FightPlacementPossiblePositionsEvent",
            message(&[bytes(1, &cells), varint(2, 1)]),
        ),
        (
            "EntitiesDispositionEvent",
            message(&[bytes(2, &message(&[varint(2, -1), varint(3, 334)]))]),
        ),
        ("FightStartEvent", Vec::new()),
        ("FightTurnListEvent", message(&[bytes(1, &entry)])),
        ("FightNewRoundEvent", message(&[varint(1, 3)])),
        ("FightTurnEvent", message(&[varint(2, 300), varint(3, 7), varint(7, 3)])),
        ("FightTurnEndEvent", message(&[varint(2, 7)])),
    ] {
        assert_eq!(decoded(readable, &body).encode(), body, "{readable}");
    }
}

#[test]
fn reads_the_fights_actions_that_move_add_or_take_out_fighters() {
    let action = |member: u32, body: &[u8]| message(&[bytes(member, body), varint(22, 5), varint(36, 7)]);
    let spawn = message(&[
        varint(1, 1),
        bytes(3, &message(&[varint(1, -5), bytes(2, &message(&[varint(3, 301)]))])),
    ]);
    let monster = message(&[bytes(3, &message(&[varint(1, 2), varint(5, 3958)]))]);
    let summon = message(&[
        bytes(1, &monster),
        bytes(2, &message(&[varint(1, 2)])),
        bytes(5, &spawn),
    ]);
    let summons = message(&[bytes(2, &message(&[bytes(1, &summon)]))]);
    let Message::GameActionFightEvent(read) = decoded("GameActionFightEvent", &action(12, &summons)) else {
        panic!("not a fight's action")
    };
    let Some(game::game_action_fight_event::Action::Summons(summons_read)) = read.action else {
        panic!("not summons: {read:?}")
    };
    let first = &summons_read.fighters.unwrap_or_default().summons[0];
    assert_eq!(
        first.positions[0].position.and_then(|actor| actor.disposition?.cell_id),
        Some(301)
    );
    assert_eq!((read.action_id, read.source_id), (5, 7));
    // Each body holds only fields our `.proto` declares: one read with another number or kind would not come back.
    for body in [
        action(3, &message(&[varint(2, -1)])),
        action(4, &message(&[varint(1, -1)])),
        action(5, &message(&[varint(1, -1), varint(2, 320), varint(3, 348)])),
        action(10, &message(&[varint(1, -1), varint(2, 320)])),
        action(12, &summons),
        action(20, &message(&[varint(1, 280), varint(2, 7)])),
        action(27, &message(&[varint(1, -1), varint(2, 342)])),
    ] {
        assert_eq!(decoded("GameActionFightEvent", &body).encode(), body);
    }
}

#[test]
fn reads_the_fights_life_and_points() {
    let action = |member: u32, body: &[u8]| message(&[bytes(member, body), varint(22, 102), varint(36, 7)]);
    let points = message(&[varint(4, 6), varint(6, -2), varint(7, 2)]);
    let characteristic = message(&[bytes(1, &points), varint(2, 1)]);
    let refresh = message(&[
        bytes(1, &message(&[varint(1, 2), bytes(4, &characteristic)])),
        varint(2, -1),
    ]);
    let Message::FightRefreshCharacterStatsEvent(read) = decoded("FightRefreshCharacterStatsEvent", &refresh) else {
        panic!("not a refresh")
    };
    let read = read.stats.unwrap_or_default().characteristics;
    assert_eq!(read[0].id, 1);
    assert!(matches!(
        read[0].kind,
        Some(Kind::Usable(game::UsableCharacteristic {
            number_6: -2,
            spent: 2,
            ..
        }))
    ));
    // Each body holds only fields our `.proto` declares: one read with another number or kind would not come back.
    for (readable, body) in [
        ("FightRefreshCharacterStatsEvent", refresh.clone()),
        (
            "GameActionFightEvent",
            action(13, &message(&[varint(2, -3), varint(3, 7)])),
        ),
        (
            "GameActionFightEvent",
            action(
                37,
                &message(&[varint(1, 4), varint(2, 0), varint(5, -1), varint(6, 40)]),
            ),
        ),
        (
            "GameActionFightEvent",
            action(39, &message(&[varint(2, -1), varint(4, 25)])),
        ),
    ] {
        assert_eq!(decoded(readable, &body).encode(), body, "{readable}");
    }
}

#[test]
fn reads_the_fights_casts_and_the_servers_texts() {
    let spell = message(&[varint(1, 5_123), varint(2, 161)]);
    let cast = message(&[bytes(2, &spell), varint(5, 300), varint(6, -2), varint(8, 1)]);
    let event = message(&[bytes(2, &cast), varint(22, 300), varint(36, 7)]);
    let Message::GameActionFightEvent(read) = decoded("GameActionFightEvent", &event) else {
        panic!("not an action")
    };
    let Some(game::game_action_fight_event::Action::Cast(read)) = read.action else {
        panic!("not a cast")
    };
    let expected = game::FightCastSpell {
        level_id: 5_123,
        spell_id: 161,
    };
    assert_eq!(read.kind, Some(game::fight_cast::Kind::Spell(expected)));
    assert_eq!((read.cell_id, read.target_id, read.critical), (300, -2, 1));
    let text = message(&[varint(2, 372), varint(3, 1), bytes(4, b"Arc")]);
    assert_eq!(
        decoded("TextInformationEvent", &text),
        Message::TextInformationEvent(game::TextInformationEvent {
            text_id: 372,
            r#type: 1,
            parameters: vec!["Arc".to_owned()],
        })
    );
    // Each body holds only fields our `.proto` declares: one read with another number or kind would not come back.
    for (readable, body) in [
        ("GameActionFightEvent", event),
        ("GameActionFightCastRequest", message(&[varint(1, 161), varint(2, 300)])),
        ("TextInformationEvent", text),
    ] {
        assert_eq!(decoded(readable, &body).encode(), body, "{readable}");
    }
}

#[test]
fn reads_a_fighters_cooldowns() {
    let cooldown = message(&[varint(2, 3), varint(3, 161)]);
    let body = message(&[varint(2, -5), bytes(4, &cooldown), bytes(4, &message(&[varint(3, 7)]))]);
    assert_eq!(
        decoded("RefreshCooldownEvent", &body),
        Message::RefreshCooldownEvent(game::RefreshCooldownEvent {
            fighter_id: -5,
            cooldowns: vec![
                game::FightSpellCooldown {
                    rounds: 3,
                    spell_id: 161,
                },
                game::FightSpellCooldown { rounds: 0, spell_id: 7 },
            ],
        })
    );
    assert_eq!(decoded("RefreshCooldownEvent", &body).encode(), body);
}

#[test]
fn reads_the_fighters_buffs_and_their_ends() {
    let end = message(&[varint(1, 2), varint(2, 5)]);
    let buff = message(&[
        varint(1, 42),
        bytes(4, &end),
        varint(5, 9),
        varint(6, 900),
        varint(8, -1),
        varint(10, -2),
        varint(11, 2),
        varint(15, 4),
        varint(16, 161),
    ]);
    let given = message(&[bytes(1, &message(&[bytes(1, &buff), varint(2, 950), varint(3, 7)]))]);
    let Message::FightEffectsEvent(read) = decoded("FightEffectsEvent", &given) else {
        panic!("not a buff")
    };
    let read = read.given.and_then(|given| given.buff).unwrap_or_default();
    assert_eq!(
        (read.uid, read.kind, read.spell_id, read.end.map(|end| end.round)),
        (9, 2, 161, Some(5))
    );
    let action = |member: u32, body: &[u8]| message(&[bytes(member, body), varint(22, 406), varint(36, 7)]);
    // Each body holds only fields our `.proto` declares: one read with another number or kind would not come back.
    for (readable, body) in [
        ("FightEffectsEvent", given.clone()),
        ("FightBuffEndEvent", message(&[varint(1, 9), varint(2, -1)])),
        (
            "GameActionFightEvent",
            action(7, &message(&[varint(1, 161), varint(2, 1), varint(4, -1)])),
        ),
        (
            "GameActionFightEvent",
            action(31, &message(&[varint(1, 9), varint(2, -1)])),
        ),
    ] {
        assert_eq!(decoded(readable, &body).encode(), body, "{readable}");
    }
}

#[test]
fn reads_the_marks_on_the_ground() {
    let action = |member: u32, body: &[u8]| message(&[bytes(member, body), varint(22, 401), varint(36, -1)]);
    let mark = message(&[
        varint(1, 1),
        varint(3, 320),
        varint(4, 4),
        varint(6, -1),
        bytes(7, &message(&[varint(4, 321)])),
        varint(11, 476),
        varint(13, 3),
        bytes(14, &message(&[varint(1, 1), varint(2, 4)])),
        varint(15, 477),
        varint(17, 9),
    ]);
    let set = action(9, &message(&[bytes(1, &mark)]));
    let Message::GameActionFightEvent(read) = decoded("GameActionFightEvent", &set) else {
        panic!("not an action")
    };
    let Some(game::game_action_fight_event::Action::MarkSet(read)) = read.action else {
        panic!("not a mark")
    };
    let read = read.mark.unwrap_or_default();
    assert_eq!((read.mark_id, read.r#type, read.cells[0].cell_id), (9, 4, 321));
    // Each body holds only fields our `.proto` declares: one read with another number or kind would not come back.
    for body in [
        set.clone(),
        action(21, &message(&[varint(1, 320), varint(2, 9), varint(4, 7)])),
        action(30, &message(&[varint(1, 9)])),
    ] {
        assert_eq!(decoded("GameActionFightEvent", &body).encode(), body);
    }
}
