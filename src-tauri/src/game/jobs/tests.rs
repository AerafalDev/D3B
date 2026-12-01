use std::time::Instant;

use super::*;
use crate::game::Character;
use crate::protocol::Message;
use crate::protocol::game::{self, JobSkill};

const MINER: i32 = 24;
const FARMER: i32 = 28;

fn described(job: i32, skills: &[i32]) -> JobDescription {
    JobDescription {
        job_id: job,
        skills: skills.iter().map(|&skill_id| JobSkill { skill_id }).collect(),
    }
}

fn experience(job: i32, level: i32, experience: i64) -> JobExperience {
    JobExperience {
        level,
        experience,
        level_floor: 100,
        job_id: job,
        next_level_floor: 200,
    }
}

#[test]
fn the_lists_give_each_profession_its_skills_level_and_experience() {
    let mut jobs = Jobs::default();
    jobs.described(&[described(MINER, &[24, 25]), described(FARMER, &[45])]);
    jobs.experienced(&[experience(MINER, 12, 150), experience(FARMER, 3, 120)]);
    assert_eq!(jobs.level(MINER), 12);
    assert_eq!(jobs.jobs[&MINER].skills, [24, 25]);
    assert_eq!(jobs.jobs[&FARMER].experience, 120);
    assert_eq!(jobs.level(1), 0, "a profession the character lacks");
}

#[test]
fn a_gain_changes_its_profession_only_and_a_level_up_its_skills_too() {
    let mut jobs = Jobs::default();
    jobs.described(&[described(MINER, &[24]), described(FARMER, &[45])]);
    jobs.experienced(&[experience(MINER, 12, 150), experience(FARMER, 3, 120)]);
    jobs.experienced(&[experience(MINER, 12, 190)]);
    assert_eq!(
        (jobs.jobs[&MINER].experience, jobs.jobs[&FARMER].experience),
        (190, 120)
    );
    jobs.levelled(13, Some(&described(MINER, &[24, 25])));
    assert_eq!(jobs.level(MINER), 13);
    assert_eq!(jobs.jobs[&MINER].skills, [24, 25]);
    jobs.levelled(14, None);
    assert_eq!(jobs.level(MINER), 13, "a level-up naming no profession changes nothing");
}

#[test]
fn the_character_follows_its_professions_and_forgets_them_at_a_new_selection() {
    let now = Instant::now();
    let chosen = Message::CharacterSelectionEvent(game::CharacterSelectionEvent {
        result: Some(game::character_selection_event::Result::Success(
            game::character_selection_event::Success {
                character: Some(game::Character { id: 1, basics: None }),
            },
        )),
    });
    let mut character = Character::default();
    for message in [
        chosen.clone(),
        Message::JobDescriptionEvent(game::JobDescriptionEvent {
            jobs: vec![described(MINER, &[24])],
        }),
        Message::JobExperiencesEvent(game::JobExperiencesEvent {
            jobs: vec![experience(MINER, 12, 150)],
        }),
        Message::JobLevelUpEvent(game::JobLevelUpEvent {
            level: 13,
            job: Some(described(MINER, &[24, 25])),
        }),
    ] {
        character.apply(&message, now, 0);
    }
    let jobs = character.view(now, 0).jobs.unwrap_or_else(|| panic!("listed"));
    assert_eq!((jobs.level(MINER), jobs.jobs[&MINER].skills.len()), (13, 2));
    character.apply(&chosen, now, 0);
    assert_eq!(character.view(now, 0).jobs, None);
}

#[test]
fn a_gain_or_a_level_up_before_the_list_changes_nothing() {
    let now = Instant::now();
    let mut character = Character::default();
    for message in [
        Message::JobExperiencesEvent(game::JobExperiencesEvent {
            jobs: vec![experience(MINER, 12, 150)],
        }),
        Message::JobLevelUpEvent(game::JobLevelUpEvent {
            level: 13,
            job: Some(described(MINER, &[24])),
        }),
    ] {
        character.apply(&message, now, 0);
    }
    assert_eq!(character.view(now, 0).jobs, None);
}

#[test]
fn the_list_alone_refreshes_the_professions_stale_mark() {
    let now = Instant::now();
    let mut character = Character::default();
    let list = Message::JobDescriptionEvent(game::JobDescriptionEvent {
        jobs: vec![described(MINER, &[24])],
    });
    character.apply(&list, now, 0);
    assert!(!character.view(now, 0).stale.jobs);
    assert!(character.view(now, 2).stale.jobs, "frames dropped since the list");
    character.apply(
        &Message::JobExperiencesEvent(game::JobExperiencesEvent {
            jobs: vec![experience(MINER, 12, 150)],
        }),
        now,
        2,
    );
    assert!(character.view(now, 2).stale.jobs, "a gain does not refresh it");
    character.apply(&list, now, 2);
    assert!(!character.view(now, 2).stale.jobs);
}
