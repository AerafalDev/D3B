//! When to write a character seen in game (the owner's choices of 2026-11-14): when it is first known, when who it is
//! changes, on another map a minute after its last write, and when another character takes the connection or the
//! connection closes, with when and where it was last seen.

use std::collections::BTreeMap;

use crate::game::{Sex, View};
use crate::storage::{CHARACTER_SCHEMA, Played};

/// How long the last sight of a character on another map waits before it is written again: the owner's "at most once a
/// minute" of 2026-11-14, so the time and the map read right to the minute even when D3B is quit while playing.
const REWRITE: u64 = 60_000;

/// What to remember of a connection's character as its views come: written when it is first known, each time its name,
/// level, breed or sex change, when it is on another map a minute after its last write, when another character
/// takes the connection, and when the connection closes, with when and where it was last seen.
#[derive(Debug, Default)]
pub(crate) struct Remembering {
    last: Option<Played>,
    written: Option<Played>,
}

impl Remembering {
    /// The characters to write after `view` came at `now` (milliseconds since 1970); `None` for `view` is the
    /// connection's close. A character whose id is not positive is none: the selection named no character.
    pub(crate) fn seen(&mut self, view: Option<&View>, now: u64) -> Vec<Played> {
        let mut written = Vec::new();
        let Some(view) = view else {
            if let Some(mut last) = self.last.take() {
                last.last_seen = now;
                written.push(last);
            }
            self.written = None;
            return written;
        };
        let Some(who) = view.who.as_ref().filter(|who| who.id > 0) else {
            return written;
        };
        let character = Played {
            schema: CHARACTER_SCHEMA,
            id: who.id,
            name: who.name.clone(),
            level: who.level,
            breed: who.breed,
            sex: who
                .sex
                .map(|sex| if sex == Sex::Female { "female" } else { "male" }.to_owned()),
            last_seen: now,
            map_id: view.map_id,
            // The player's, which the file keeps (`Store::remember`).
            blueprint: None,
            settings: BTreeMap::new(),
            blueprint_version: None,
            dropped: Vec::new(),
        };
        if let Some(mut other) = self.last.take_if(|last| last.id != character.id) {
            other.last_seen = now;
            written.push(other);
            self.written = None;
        }
        let who_it_is = |played: &Played| {
            (
                played.id,
                played.name.clone(),
                played.level,
                played.breed,
                played.sex.clone(),
            )
        };
        let changed = self
            .written
            .as_ref()
            .is_none_or(|before| who_it_is(before) != who_it_is(&character));
        let moved = self
            .written
            .as_ref()
            .is_some_and(|before| before.map_id != character.map_id && now >= before.last_seen.saturating_add(REWRITE));
        if changed || moved {
            self.written = Some(character.clone());
            written.push(character.clone());
        }
        self.last = Some(character);
        written
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Who;

    const KALYX: i64 = 0x9e_447f_0126;
    const MINUTE: u64 = 60_000;

    fn view(id: i64, name: &str, level: i32, map_id: Option<i64>) -> View {
        let who = Who {
            id,
            name: name.into(),
            level,
            breed: 8,
            sex: Some(Sex::Male),
        };
        View {
            who: Some(who),
            map_id,
            ..View::default()
        }
    }

    fn names(written: &[Played]) -> Vec<(&str, i32, u64, Option<i64>)> {
        written
            .iter()
            .map(|it| (it.name.as_str(), it.level, it.last_seen, it.map_id))
            .collect()
    }

    #[test]
    fn a_character_is_written_when_first_known_and_when_who_it_is_changes() {
        let mut remembering = Remembering::default();
        assert_eq!(remembering.seen(Some(&View::default()), 1), [], "not known yet");
        assert_eq!(
            names(&remembering.seen(Some(&view(KALYX, "Kalyx", 54, Some(1))), 2)),
            [("Kalyx", 54, 2, Some(1))]
        );
        assert_eq!(
            remembering.seen(Some(&view(KALYX, "Kalyx", 54, Some(1))), 3),
            [],
            "nothing new"
        );
        assert_eq!(
            names(&remembering.seen(Some(&view(KALYX, "Kalyx", 55, Some(1))), 4)),
            [("Kalyx", 55, 4, Some(1))]
        );
        assert_eq!(
            names(&remembering.seen(Some(&view(KALYX, "Kalix", 55, Some(1))), 5)),
            [("Kalix", 55, 5, Some(1))]
        );
        let mut female = view(KALYX, "Kalix", 55, Some(1));
        if let Some(who) = female.who.as_mut() {
            who.sex = Some(Sex::Female);
        }
        assert_eq!(remembering.seen(Some(&female), 6).len(), 1, "its sex too");
    }

    #[test]
    fn another_map_is_written_a_minute_after_the_last_write() {
        let mut remembering = Remembering::default();
        remembering.seen(Some(&view(KALYX, "Kalyx", 54, Some(1))), 0);
        assert_eq!(
            remembering.seen(Some(&view(KALYX, "Kalyx", 54, Some(2))), MINUTE - 1),
            [],
            "within the minute"
        );
        let moved = remembering.seen(Some(&view(KALYX, "Kalyx", 54, Some(3))), MINUTE);
        assert_eq!(names(&moved), [("Kalyx", 54, MINUTE, Some(3))]);
        assert_eq!(
            remembering.seen(Some(&view(KALYX, "Kalyx", 54, Some(3))), 3 * MINUTE),
            [],
            "the same map"
        );
    }

    #[test]
    fn a_closed_connection_or_another_character_writes_when_and_where_the_first_was_last_seen() {
        let mut remembering = Remembering::default();
        remembering.seen(Some(&view(KALYX, "Kalyx", 54, Some(1))), 2);
        remembering.seen(Some(&view(KALYX, "Kalyx", 54, Some(7))), 3);
        let switched = remembering.seen(Some(&view(KALYX + 0x1_0000, "Orrin", 23, Some(9))), 4);
        assert_eq!(names(&switched), [("Kalyx", 54, 4, Some(7)), ("Orrin", 23, 4, Some(9))]);
        assert_eq!(names(&remembering.seen(None, 9)), [("Orrin", 23, 9, Some(9))]);
        assert_eq!(remembering.seen(None, 10), [], "closed once");
    }

    #[test]
    fn a_selection_that_named_no_character_writes_nothing() {
        let mut remembering = Remembering::default();
        assert_eq!(remembering.seen(Some(&view(0, "", 0, None)), 1), []);
        assert_eq!(remembering.seen(Some(&view(-5, "Odd", 1, None)), 1), []);
        assert_eq!(remembering.seen(None, 2), [], "and nothing at close");
    }
}
