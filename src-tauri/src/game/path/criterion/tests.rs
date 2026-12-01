use std::collections::HashMap;

use super::*;

/// A character of level 60, holding 3 of item 289, a miner (job 24) of level 40, on map 1 of sub-area 2 of area 3.
fn facts() -> Facts {
    Facts {
        level: Some(60),
        items: Some(HashMap::from([(289, 3)])),
        jobs: Some(HashMap::from([(24, 40)])),
    }
}

const HERE: At = At {
    map: Some(1),
    sub_area: Some(2),
    area: Some(3),
    cell: None,
};

fn answer(text: &str) -> Answer {
    Criterion::read(text).answer(&facts(), HERE)
}

#[test]
fn the_level_is_compared_by_each_operator() {
    assert_eq!(answer("PL>50"), Answer::Met);
    assert_eq!(answer("PL<50"), Answer::Unmet);
    assert_eq!(answer("PL=60"), Answer::Met);
    assert_eq!(answer("PL!60"), Answer::Unmet);
}

#[test]
fn an_object_held_alone_or_against_a_count() {
    assert_eq!(answer("PO=289"), Answer::Met);
    assert_eq!(answer("PO!289"), Answer::Unmet);
    assert_eq!(answer("PO!1"), Answer::Met, "none of item 1");
    assert_eq!(answer("PO>289,2"), Answer::Met);
    assert_eq!(answer("PO<289,3"), Answer::Unmet);
    assert_eq!(answer("PO>1,0"), Answer::Unmet);
}

#[test]
fn a_profession_had_or_above_a_level() {
    assert_eq!(answer("PJ=24"), Answer::Met);
    assert_eq!(answer("Pj>24,39"), Answer::Met);
    assert_eq!(answer("PJ>65,99"), Answer::Unmet, "no tailor");
}

#[test]
fn the_place_is_compared() {
    assert_eq!(answer("Pm=1"), Answer::Met);
    assert_eq!(answer("PB!2"), Answer::Unmet);
    assert_eq!(answer("Po=3"), Answer::Met);
}

#[test]
fn a_cell_condition_is_met_while_planning_and_compared_on_a_cell() {
    assert_eq!(answer("#(PC=447|PC=475)"), Answer::Met);
    let on = At {
        cell: Some(475),
        ..HERE
    };
    assert_eq!(Criterion::read("#(PC=447|PC=475)").answer(&facts(), on), Answer::Met);
    let off = At { cell: Some(1), ..HERE };
    assert_eq!(Criterion::read("#(PC=447|PC=475)").answer(&facts(), off), Answer::Unmet);
}

#[test]
fn an_all_group_is_unmet_on_one_unmet_and_met_only_when_all_are() {
    assert_eq!(answer("PL>50&PO=289"), Answer::Met);
    assert_eq!(answer("PL>50&Qf=1201"), Answer::Unknown, "a quest D3B does not know");
    assert_eq!(answer("PL<50&Qf=1201"), Answer::Unmet, "unmet whatever the quest");
}

#[test]
fn an_any_group_is_met_on_one_met_and_unmet_only_when_all_are() {
    assert_eq!(answer("PL<50|PO=289"), Answer::Met);
    assert_eq!(answer("PL<50|Qf=1201"), Answer::Unknown);
    assert_eq!(answer("PL>50|Qf=1201"), Answer::Met, "met whatever the quest");
    assert_eq!(answer("PL<50|PO!289"), Answer::Unmet);
}

#[test]
fn nested_groups_answer_from_the_inside_out() {
    assert_eq!(answer("(PL>50&(PO=1|PJ=24))&Pm=1"), Answer::Met);
    assert_eq!(answer("(PL>50&(PO=1|PJ=25))&Pm=1"), Answer::Unmet);
}

#[test]
fn what_d3b_cannot_read_is_unknown() {
    assert_eq!(answer("SC=3"), Answer::Unknown, "a code D3B does not know");
    assert_eq!(answer("POE15990,1"), Answer::Unknown, "an operator D3B does not know");
    assert_eq!(answer("HP=true"), Answer::Unknown, "a value that is no number");
    assert_eq!(answer("[212599815,142]PJ>24,1"), Answer::Unknown, "a context");
    assert_eq!(answer("PL>50&PO=289|PJ=24"), Answer::Unknown, "a group mixing & and |");
    assert_eq!(answer("(PL>50"), Answer::Unknown, "a bracket never closed");
    assert_eq!(answer("PL>50)"), Answer::Unknown, "a bracket closing nothing");
    assert_eq!(answer("P"), Answer::Unknown);
    assert_eq!(answer(""), Answer::Unknown);
}

#[test]
fn what_d3b_does_not_know_of_the_character_is_unknown() {
    let blank = Facts::default();
    for text in ["PL>1", "PO=289", "PJ=24"] {
        assert_eq!(Criterion::read(text).answer(&blank, HERE), Answer::Unknown, "{text}");
    }
    for text in ["Pm=1", "PB=2", "Po=3"] {
        assert_eq!(
            Criterion::read(text).answer(&facts(), At::default()),
            Answer::Unknown,
            "{text}"
        );
    }
}

#[test]
fn a_context_inside_an_any_group_leaves_the_others_to_answer() {
    assert_eq!(answer("([212599815,142]PJ>65,99|PJ>24,39)"), Answer::Met);
}

#[test]
fn a_context_never_closed_is_unreadable_and_one_before_a_group_leaves_the_others_to_answer() {
    assert_eq!(answer("[212599815"), Answer::Unknown);
    assert_eq!(answer("PL>1|[5"), Answer::Unknown);
    assert_eq!(answer("PL>1|[1,2](PJ>24,1)"), Answer::Met);
}

#[test]
fn values_spaces_and_joints_as_the_client_writes_them() {
    assert_eq!(answer("PL>-1"), Answer::Met, "a negative value");
    assert_eq!(answer("PL > 50"), Answer::Met, "spaces");
    assert_eq!(answer("PL>1&"), Answer::Unknown, "a joint with nothing after it");
    assert_eq!(
        answer("PL>1&#(PC=1)"),
        Answer::Met,
        "a cell group after a condition, planned"
    );
}

#[test]
fn the_facts_come_from_the_view_once_read() {
    use crate::game::{Character, View};
    use crate::protocol::Message;
    use crate::protocol::game;

    assert_eq!(
        Facts::of(&View::default()),
        Facts::default(),
        "nothing read, nothing known"
    );
    let now = std::time::Instant::now();
    let mut character = Character::default();
    let stack = |uid, item_id, quantity| game::InventoryObject {
        item: Some(game::ObjectItem { quantity, item_id, uid }),
        position: 63,
    };
    for message in [
        Message::CharacterSelectionEvent(game::CharacterSelectionEvent {
            result: Some(game::character_selection_event::Result::Success(
                game::character_selection_event::Success {
                    character: Some(game::Character {
                        id: 1,
                        basics: Some(game::CharacterBasics {
                            level: Some(60),
                            name: "Lyra".into(),
                            look: None,
                        }),
                    }),
                },
            )),
        }),
        Message::InventoryContentEvent(game::InventoryContentEvent {
            objects: vec![stack(10, 289, 3), stack(11, 289, 2)],
            kamas: 0,
        }),
        Message::JobDescriptionEvent(game::JobDescriptionEvent {
            jobs: vec![game::JobDescription {
                job_id: 24,
                skills: Vec::new(),
            }],
        }),
        Message::JobExperiencesEvent(game::JobExperiencesEvent {
            jobs: vec![game::JobExperience {
                level: 40,
                experience: 0,
                level_floor: 0,
                job_id: 24,
                next_level_floor: 0,
            }],
        }),
    ] {
        character.apply(&message, now, 0);
    }
    let facts = Facts::of(&character.view(now, 0));
    assert_eq!(facts.level, Some(60));
    assert_eq!(facts.items, Some(HashMap::from([(289, 5)])), "two stacks of one item");
    assert_eq!(facts.jobs, Some(HashMap::from([(24, 40)])));
}

#[test]
#[ignore = "needs the game data: set D3B_DATA"]
fn the_graphs_criteria_answered_for_a_character_of_level_200() {
    use crate::data::{Manifest, WorldGraph};

    let data = std::path::PathBuf::from(std::env::var_os("D3B_DATA").unwrap_or_else(|| panic!("set D3B_DATA")));
    let manifest = Manifest::load(&data).unwrap_or_else(|error| panic!("{error}"));
    let graph = WorldGraph::load(&data, &manifest).unwrap_or_else(|error| panic!("{error}"));
    let facts = Facts {
        level: Some(200),
        items: Some(HashMap::new()),
        jobs: Some(HashMap::new()),
    };
    let (mut met, mut unmet, mut unknown) = (0, 0, 0);
    for edge in &graph.edges {
        for transition in &edge.transitions {
            let Some(text) = transition.criterion.as_deref().filter(|text| !text.trim().is_empty()) else {
                continue;
            };
            match Criterion::read(text).answer(&facts, At::default()) {
                Answer::Met => met += 1,
                Answer::Unmet => unmet += 1,
                Answer::Unknown => unknown += 1,
            }
        }
    }
    eprintln!("criteria for level 200, nothing held: met {met}, unmet {unmet}, unknown {unknown}");
    // On 2026-12-01, the graph of 3.7.14.18 (format 6): 38 met, 178 unmet, 784 unknown.
    if manifest.build == "3.7.14.18" {
        assert_eq!((met, unmet, unknown), (38, 178, 784));
    }
    assert!(met > 0 && unmet > 0 && unknown > 0);
}
