//! Each character's History (B9b; the owner, 2026-12-01): every change of its run (its state, the node where it stops,
//! the blueprint) and every text its Notify nodes tell, written to its journal on disk by a thread of its own and told
//! to the webview as [`HistoryAdded`]; the last 24 hours read back by [`character_history`]. The acts' outcomes join
//! them from step 4's R3.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::Manager;
use tauri_specta::Event;

use super::run::RunStatus;
use crate::ipc::shared::{PlayersFiles, Unfinished, blocking};
use crate::storage::journal::MOST;

/// How often the journals are pruned while the app runs, besides at its start.
const PRUNED_EVERY: Duration = Duration::from_hours(1);

/// How far back the History is read: the last day (the owner, 2026-12-01).
const READ_BACK: u64 = 24 * 60 * 60 * 1_000;

/// An entry of a character's History.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum HistoryEntry {
    /// The run changed: its state, the node it works on, the blueprint it keeps its copy of.
    Run {
        /// When, in milliseconds since 1970.
        at: f64,
        status: RunStatus,
        blueprint: Option<String>,
    },
    /// A Notify node told this text.
    Notice { at: f64, text: String },
}

impl HistoryEntry {
    /// When it happened, in milliseconds since 1970.
    fn at(&self) -> f64 {
        match self {
            Self::Run { at, .. } | Self::Notice { at, .. } => *at,
        }
    }
}

/// Entries were added to a character's History, those of one moment together: a Notify in a fast loop is one event,
/// not one per text.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct HistoryAdded {
    /// The character's file name, `<server>-<id>`.
    pub key: String,
    pub entries: Vec<HistoryEntry>,
}

/// Why a character's History was not read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum HistoryError {
    NoSuchCharacter,
    NoFolder,
    /// The system could not read a journal: its own words.
    NotRead {
        reason: String,
    },
}

impl Unfinished for HistoryError {
    fn unfinished(reason: String) -> Self {
        Self::NotRead { reason }
    }
}

/// The writer of the journals.
pub(super) struct JournalWriter(mpsc::Sender<(String, Vec<HistoryEntry>)>);

impl JournalWriter {
    /// Hands `entries` of the character `key` to the writer and tells the webview in one event; returns at once.
    pub(super) fn add(&self, app: &tauri::AppHandle, key: &str, entries: Vec<HistoryEntry>) {
        let _ = HistoryAdded {
            key: key.to_owned(),
            entries: entries.clone(),
        }
        .emit(app);
        let _ = self.0.send((key.to_owned(), entries));
    }
}

/// When the journals are pruned next: a deadline of its own, which entries coming in never put off.
pub(super) struct Schedule {
    next: Instant,
}

impl Schedule {
    /// The first prune at `now`.
    pub(super) fn new(now: Instant) -> Self {
        Self { next: now }
    }

    /// Whether a prune is due at `now`; when it is, the next is [`PRUNED_EVERY`] later.
    pub(super) fn due(&mut self, now: Instant) -> bool {
        if now < self.next {
            return false;
        }
        self.next = now + PRUNED_EVERY;
        true
    }

    /// How long to wait at `now` before the next prune.
    pub(super) fn wait(&self, now: Instant) -> Duration {
        self.next.saturating_duration_since(now)
    }
}

/// Starts the writer, which prunes the journals at once and each hour, and ends with the app.
pub(super) fn start(app: &tauri::AppHandle) -> JournalWriter {
    let (sender, received) = mpsc::channel::<(String, Vec<HistoryEntry>)>();
    let app = app.clone();
    std::thread::spawn(move || {
        let mut schedule = Schedule::new(Instant::now());
        loop {
            if schedule.due(Instant::now()) {
                prune(&app);
            }
            match received.recv_timeout(schedule.wait(Instant::now())) {
                Ok((key, entries)) => {
                    for entry in &entries {
                        append(&app, &key, entry);
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
        }
    });
    JournalWriter(sender)
}

/// Now, in milliseconds since 1970.
pub(super) fn now() -> u64 {
    let since = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
}

fn append(app: &tauri::AppHandle, key: &str, entry: &HistoryEntry) {
    let Some(files) = app.try_state::<PlayersFiles>() else {
        return;
    };
    let Some(store) = files.store() else { return };
    // A history entry's fields always serialize.
    let line = serde_json::to_value(entry).unwrap_or_else(|error| unreachable!("{error}"));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a moment since 1970 in milliseconds, positive and far within u64"
    )]
    let at = entry.at() as u64;
    if let Err(error) = store.append_journal(key, at, &line) {
        tauri_plugin_log::log::warn!("{key}'s History is not written: {error}");
    }
}

fn prune(app: &tauri::AppHandle) {
    let Some(files) = app.try_state::<PlayersFiles>() else {
        return;
    };
    let Some(store) = files.store() else { return };
    if let Err(error) = store.prune_journal(now(), MOST) {
        tauri_plugin_log::log::warn!("the journals are not pruned: {error}");
    }
}

/// The character `key`'s History of the last 24 hours, oldest first.
pub(super) fn read(files: &PlayersFiles, key: &str, now: u64) -> Result<Vec<HistoryEntry>, HistoryError> {
    let store = files.store().ok_or(HistoryError::NoFolder)?;
    let lines = store
        .read_journal(key, now.saturating_sub(READ_BACK), now)
        .map_err(|error| match error {
            crate::storage::StorageError::NoSuchCharacter { .. } => HistoryError::NoSuchCharacter,
            error => HistoryError::NotRead {
                reason: error.to_string(),
            },
        })?;
    // A line another version wrote, of a kind this one does not know, is left out.
    Ok(lines
        .into_iter()
        .filter_map(|line| serde_json::from_value(line).ok())
        .collect())
}

/// The character `key`'s History of the last 24 hours, oldest first, for the History view.
#[tauri::command]
#[specta::specta]
pub async fn character_history(app: tauri::AppHandle, key: String) -> Result<Vec<HistoryEntry>, HistoryError> {
    blocking(move || read(&app.state::<PlayersFiles>(), &key, now())).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::Store;
    use crate::storage::tests::Folder;

    const KEY: &str = "294-679681556774";
    const NOW: u64 = 1_796_119_200_000;

    #[expect(
        clippy::cast_precision_loss,
        reason = "a test's moments, far within f64's exact integers"
    )]
    fn notice(at: u64, text: &str) -> HistoryEntry {
        HistoryEntry::Notice {
            at: at as f64,
            text: text.to_owned(),
        }
    }

    #[test]
    fn the_last_24_hours_are_read_back_and_a_line_of_another_kind_is_left_out() {
        let folder = Folder::new("history-read");
        let store = Store::new(folder.path().to_path_buf());
        let write = |at: u64, entry: &HistoryEntry| {
            let line = serde_json::to_value(entry).unwrap_or_default();
            store
                .append_journal(KEY, at, &line)
                .unwrap_or_else(|error| panic!("{error}"));
        };
        let old = NOW - READ_BACK - 1;
        write(old, &notice(old, "too old"));
        write(NOW - 60_000, &notice(NOW - 60_000, "kept"));
        let paused = HistoryEntry::Run {
            at: 1_796_119_190_000.0,
            status: RunStatus::Paused,
            blueprint: Some("harvest".to_owned()),
        };
        write(NOW - 10_000, &paused);
        store
            .append_journal(KEY, NOW, &serde_json::json!({"kind": "walk", "at": NOW}))
            .unwrap_or_else(|error| panic!("{error}"));
        let files = PlayersFiles::new(Some(store));
        assert_eq!(read(&files, KEY, NOW), Ok(vec![notice(NOW - 60_000, "kept"), paused]));
    }

    #[test]
    fn the_journals_are_pruned_at_start_then_each_hour_whatever_comes_in() {
        let at = Instant::now();
        let mut schedule = Schedule::new(at);
        assert!(schedule.due(at), "at start");
        assert!(!schedule.due(at + Duration::from_secs(1)));
        // Entries coming in each minute never put the hour off: the wait counts down to it.
        assert_eq!(schedule.wait(at + Duration::from_mins(59)), Duration::from_mins(1));
        assert!(!schedule.due(at + Duration::from_mins(59)));
        assert!(schedule.due(at + PRUNED_EVERY));
        assert_eq!(schedule.wait(at + PRUNED_EVERY), PRUNED_EVERY);
    }

    #[test]
    fn no_folder_or_a_key_that_is_not_a_characters_reads_nothing() {
        assert_eq!(read(&PlayersFiles::new(None), KEY, NOW), Err(HistoryError::NoFolder));
        let folder = Folder::new("history-key");
        let files = PlayersFiles::new(Some(Store::new(folder.path().to_path_buf())));
        assert_eq!(read(&files, "../x", NOW), Err(HistoryError::NoSuchCharacter));
        assert_eq!(read(&files, KEY, NOW), Ok(Vec::new()), "no journal yet");
    }
}
