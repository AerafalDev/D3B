//! The character's professions (`docs/game.md`, "Jobs"; step 4's F4): each one's level, experience and floors, and the
//! skills it offers, listed on entering the game, then each change (verified on the owner's captures of 3.7.14.18:
//! `JobExperiencesEvent` lists every profession on entering the game, then one at a time as it gains experience;
//! `JobLevelUpEvent` gives a new level and its skills).

use std::collections::BTreeMap;

use crate::protocol::game::{JobDescription, JobExperience};

/// One profession of the character.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Job {
    pub level: i32,
    pub experience: i64,
    /// The experience of the level's floor and of the next level's, 0 at the last level.
    pub level_floor: i64,
    pub next_level_floor: i64,
    /// The skills it lets the character use, by their ids in the game data's skills.
    pub skills: Vec<i32>,
}

/// The character's professions by their ids in the game data's jobs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Jobs {
    pub jobs: BTreeMap<i32, Job>,
}

impl Jobs {
    /// The skills of `described`, each profession's replaced whole.
    pub(super) fn described(&mut self, described: &[JobDescription]) {
        for description in described {
            self.jobs.entry(description.job_id).or_default().skills = skills_of(description);
        }
    }

    /// The level and experience of `experiences`, each profession's replaced.
    pub(super) fn experienced(&mut self, experiences: &[JobExperience]) {
        for experience in experiences {
            let job = self.jobs.entry(experience.job_id).or_default();
            job.level = experience.level;
            job.experience = experience.experience;
            job.level_floor = experience.level_floor;
            job.next_level_floor = experience.next_level_floor;
        }
    }

    /// A profession's new `level`, and the skills it now offers; one naming no profession changes nothing. Its
    /// experience and floors stay the last level's until the gain that follows each level-up (844 of 844 on the
    /// owner's captures of 3.7.14.18).
    pub(super) fn levelled(&mut self, level: i32, described: Option<&JobDescription>) {
        let Some(description) = described else { return };
        let job = self.jobs.entry(description.job_id).or_default();
        job.level = level;
        job.skills = skills_of(description);
    }

    /// The level of the profession `job`, 0 when the character has none.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the world graph's criteria read it from step 4's paths")
    )]
    pub(crate) fn level(&self, job: i32) -> i32 {
        self.jobs.get(&job).map_or(0, |job| job.level)
    }
}

fn skills_of(description: &JobDescription) -> Vec<i32> {
    description.skills.iter().map(|skill| skill.skill_id).collect()
}

#[cfg(test)]
mod tests;
