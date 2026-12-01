//! The characters' History on disk (B9b; the owner, 2026-12-01, as `main`'s D504): `journal/<server>-<id>/<day>.jsonl`,
//! one JSON line per entry, appended as it comes, the day `YYYY-MM-DD` in UTC. Kept 7 days and 250 MB in all, the
//! oldest days removed first. A log, appended line by line rather than written whole: a line cut by a crash is skipped
//! when read, the others kept.

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::store::{StorageError, Store};

/// The folder of the journals, in the player's folder.
const JOURNAL: &str = "journal";

/// How many days of History are kept.
pub(crate) const DAYS: u64 = 7;

/// The most the journals hold in all, in bytes.
pub(crate) const MOST: u64 = 250 * 1024 * 1024;

const DAY_MS: u64 = 24 * 60 * 60 * 1_000;

impl Store {
    fn journal(&self) -> PathBuf {
        self.root().join(JOURNAL)
    }

    /// The folder of the character `key`'s journal; a key that is not `<server>-<id>` names none.
    fn journal_of(&self, key: &str) -> Result<PathBuf, StorageError> {
        let shaped = key
            .split_once('-')
            .is_some_and(|(server, id)| [server, id].iter().all(|part| part.parse::<u64>().is_ok()));
        if !shaped {
            return Err(StorageError::NoSuchCharacter { key: key.to_owned() });
        }
        Ok(self.journal().join(key))
    }

    /// Appends `entry`, which happened at `at` (milliseconds since 1970), to the character `key`'s journal of that day.
    pub(crate) fn append_journal(&self, key: &str, at: u64, entry: &Value) -> Result<(), StorageError> {
        let folder = self.journal_of(key)?;
        let path = folder.join(format!("{}.jsonl", day(at)));
        // A JSON value always serializes.
        let mut line = serde_json::to_string(entry).unwrap_or_else(|error| unreachable!("{error}"));
        line.push('\n');
        let written = fs::create_dir_all(&folder).and_then(|()| {
            let mut file = fs::OpenOptions::new().create(true).append(true).open(&path)?;
            file.write_all(line.as_bytes())
        });
        written.map_err(|source| StorageError::Write { path, source })
    }

    /// The character `key`'s entries from `since` (milliseconds since 1970) to now, oldest first, each read back with
    /// its `at`; a line that does not read is skipped.
    pub(crate) fn read_journal(&self, key: &str, since: u64, now: u64) -> Result<Vec<Value>, StorageError> {
        let folder = self.journal_of(key)?;
        #[expect(
            clippy::cast_precision_loss,
            reason = "a moment in milliseconds since 1970, far within f64's exact integers"
        )]
        let from = since as f64;
        let mut entries = Vec::new();
        for days in since / DAY_MS..=now / DAY_MS {
            let path = folder.join(format!("{}.jsonl", day(days * DAY_MS)));
            let text = match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(source) => return Err(StorageError::Unreadable { path, source }),
            };
            entries.extend(
                text.lines()
                    .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                    .filter(|entry| entry.get("at").and_then(Value::as_f64).is_some_and(|at| at >= from)),
            );
        }
        Ok(entries)
    }

    /// Removes the days older than [`DAYS`] at `now`, then the oldest days until the journals hold at most `most` bytes.
    pub(crate) fn prune_journal(&self, now: u64, most: u64) -> Result<(), StorageError> {
        let mut days = match days_in(&self.journal()) {
            Ok(days) => days,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(source) => {
                return Err(StorageError::Unreadable {
                    path: self.journal(),
                    source,
                });
            }
        };
        let oldest = day(now.saturating_sub(DAYS * DAY_MS));
        // The oldest first: a day's name sorts as its date.
        days.sort_by(|a, b| a.0.cmp(&b.0));
        let mut total: u64 = days.iter().map(|(_, _, size)| size).sum();
        for (name, path, size) in days {
            if name.as_str() < oldest.as_str() || total > most {
                match fs::remove_file(&path) {
                    // Another prune may have removed it first: it is gone either way.
                    Ok(()) => {}
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(source) => return Err(StorageError::Write { path, source }),
                }
                total -= size;
            }
        }
        Ok(())
    }
}

/// Every day's file under `journal`, by its day, its path and its size.
fn days_in(journal: &Path) -> io::Result<Vec<(String, PathBuf, u64)>> {
    let mut days = Vec::new();
    for character in fs::read_dir(journal)? {
        let character = character?.path();
        if !character.is_dir() {
            continue;
        }
        for file in fs::read_dir(&character)? {
            let file = file?;
            let path = file.path();
            let name = path.file_stem().and_then(|name| name.to_str()).map(str::to_owned);
            if let Some(name) = name.filter(|_| path.extension().is_some_and(|it| it == "jsonl")) {
                days.push((name, path, file.metadata()?.len()));
            }
        }
    }
    Ok(days)
}

/// The day of `at` (milliseconds since 1970) in UTC, `YYYY-MM-DD`: Howard Hinnant's days-to-civil algorithm.
pub(crate) fn day(at: u64) -> String {
    let days = i64::try_from(at / DAY_MS).unwrap_or(i64::MAX) + 719_468;
    let era = days.div_euclid(146_097);
    let of_era = days.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * of_year + 2) / 153;
    let day = of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::storage::tests::Folder;

    const KEY: &str = "294-679681556774";
    /// 2026-12-01 at 10:00 UTC.
    const NOW: u64 = 1_796_119_200_000;

    #[test]
    fn a_day_is_its_utc_date() {
        assert_eq!(day(0), "1970-01-01");
        assert_eq!(day(NOW), "2026-12-01");
        assert_eq!(day(951_782_400_000), "2000-02-29", "a leap day");
    }

    #[test]
    fn entries_appended_are_read_back_from_their_days_since_a_moment() {
        let folder = Folder::new("journal-read");
        let store = Store::new(folder.path().to_path_buf());
        let yesterday = NOW - DAY_MS;
        for (at, text) in [(yesterday - 1_000, "old"), (yesterday, "a"), (NOW, "b")] {
            store
                .append_journal(KEY, at, &json!({"at": at, "text": text}))
                .unwrap_or_else(|error| panic!("{error}"));
        }
        let read = store
            .read_journal(KEY, yesterday, NOW)
            .unwrap_or_else(|error| panic!("{error}"));
        let texts: Vec<_> = read.iter().filter_map(|entry| entry["text"].as_str()).collect();
        assert_eq!(texts, ["a", "b"]);
        assert!(folder.path().join(format!("journal/{KEY}/2026-12-01.jsonl")).exists());
        assert_eq!(
            store.read_journal("294-1", 0, NOW).ok(),
            Some(Vec::new()),
            "no journal yet"
        );
    }

    #[test]
    fn a_line_cut_by_a_crash_is_skipped_the_others_kept() {
        let folder = Folder::new("journal-cut");
        let store = Store::new(folder.path().to_path_buf());
        store
            .append_journal(KEY, NOW, &json!({"at": NOW}))
            .unwrap_or_else(|error| panic!("{error}"));
        let path = folder.path().join(format!("journal/{KEY}/2026-12-01.jsonl"));
        let mut text = fs::read_to_string(&path).unwrap_or_default();
        text.push_str("{\"at\": 17961");
        fs::write(&path, text).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(store.read_journal(KEY, 0, NOW).map(|it| it.len()).ok(), Some(1));
    }

    #[test]
    fn days_older_than_a_week_go_then_the_oldest_beyond_the_size() {
        let folder = Folder::new("journal-prune");
        let store = Store::new(folder.path().to_path_buf());
        for days in [8, 3, 1, 0] {
            let at = NOW - days * DAY_MS;
            store
                .append_journal(KEY, at, &json!({"at": at}))
                .unwrap_or_else(|error| panic!("{error}"));
        }
        let kept = |store: &Store| {
            let mut names: Vec<_> = days_in(&store.journal())
                .unwrap_or_default()
                .into_iter()
                .map(|(name, _, _)| name)
                .collect();
            names.sort();
            names
        };
        store.prune_journal(NOW, MOST).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(kept(&store), ["2026-11-28", "2026-11-30", "2026-12-01"], "a week kept");
        // Each day holds one line of 22 bytes: 50 keeps two.
        store.prune_journal(NOW, 50).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(kept(&store), ["2026-11-30", "2026-12-01"], "the oldest beyond the size");
    }

    #[test]
    fn a_key_that_is_not_a_characters_names_no_journal() {
        let folder = Folder::new("journal-key");
        let store = Store::new(folder.path().to_path_buf());
        assert!(store.append_journal("../settings", NOW, &json!({})).is_err());
        assert!(store.read_journal("a-1", 0, NOW).is_err());
    }
}
