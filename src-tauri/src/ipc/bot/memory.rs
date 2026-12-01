//! The runs' memory written to the player's folder (the owner, 2026-12-01): each change within 5 seconds, the last value
//! of a burst only, on a thread of its own so that no actor waits on the disk. Memory changed in the last seconds before
//! the app quits is lost; a run reads what was written at its next Play.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use tauri::Manager;

use crate::ipc::shared::PlayersFiles;
use crate::storage::key_of;
use crate::storage::runs::Memory;

/// The most often a character's memory of one blueprint is written.
const EVERY: Duration = Duration::from_secs(5);

/// The longest the writer sleeps with nothing due, so that it never waits without a deadline.
const IDLE: Duration = Duration::from_secs(60);

/// A character's memory of one blueprint: the character's key, the blueprint's id.
type Of = (String, String);

/// The memories changed and not written yet, and when each was last written.
#[derive(Default)]
pub(super) struct Throttle {
    pending: HashMap<Of, Memory>,
    written: HashMap<Of, Instant>,
}

impl Throttle {
    /// The memory of `of` changed at `now`: the last value is the one written.
    pub(super) fn put(&mut self, of: Of, memory: Memory) {
        self.pending.insert(of, memory);
    }

    /// The memories due at `now`, each counted as written: those never written, or last written [`EVERY`] ago.
    pub(super) fn due(&mut self, now: Instant) -> Vec<(Of, Memory)> {
        let ready: Vec<Of> = self
            .pending
            .keys()
            .filter(|of| {
                self.written
                    .get(*of)
                    .is_none_or(|at| now.saturating_duration_since(*at) >= EVERY)
            })
            .cloned()
            .collect();
        ready
            .into_iter()
            .filter_map(|of| {
                let memory = self.pending.remove(&of)?;
                self.written.insert(of.clone(), now);
                Some((of, memory))
            })
            .collect()
    }

    /// When the next pending memory is due, if one is.
    pub(super) fn next(&self) -> Option<Instant> {
        self.pending
            .keys()
            .filter_map(|of| self.written.get(of).map(|at| *at + EVERY))
            .min()
    }
}

/// The writer of the runs' memory, and the last memory told of each character's blueprint, which Play reads before the
/// file: the writer may hold a newer value than the file for up to [`EVERY`].
pub(super) struct MemoryWriter {
    sender: mpsc::Sender<(Of, Memory)>,
    latest: Arc<Mutex<HashMap<Of, Memory>>>,
}

impl MemoryWriter {
    /// Hands the memory of `character`'s `blueprint` to the writer; returns at once.
    pub(super) fn put(&self, character: i64, blueprint: &str, memory: &Memory) {
        let of = (key_of(character), blueprint.to_owned());
        self.latest
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(of.clone(), memory.clone());
        let _ = self.sender.send((of, memory.clone()));
    }

    /// The last memory told of the character `key`'s `blueprint` since D3B started, if one was.
    pub(super) fn latest(&self, key: &str, blueprint: &str) -> Option<Memory> {
        let latest = self.latest.lock().unwrap_or_else(PoisonError::into_inner);
        latest.get(&(key.to_owned(), blueprint.to_owned())).cloned()
    }
}

/// Starts the writer, which ends with the app.
pub(super) fn start(app: &tauri::AppHandle) -> MemoryWriter {
    let app = app.clone();
    spawn(move |key, blueprint, memory| write(&app, key, blueprint, memory)).0
}

/// Starts a writer handing each memory due to `write`, on a thread that ends once the writer is dropped.
fn spawn(mut write: impl FnMut(&str, &str, &Memory) + Send + 'static) -> (MemoryWriter, JoinHandle<()>) {
    let (sender, received) = mpsc::channel::<(Of, Memory)>();
    let thread = std::thread::spawn(move || {
        let mut throttle = Throttle::default();
        loop {
            let wait = throttle
                .next()
                .map_or(IDLE, |at| at.saturating_duration_since(Instant::now()));
            match received.recv_timeout(wait) {
                Ok((of, memory)) => throttle.put(of, memory),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
            for ((key, blueprint), memory) in throttle.due(Instant::now()) {
                write(&key, &blueprint, &memory);
            }
        }
    });
    let writer = MemoryWriter {
        sender,
        latest: Arc::default(),
    };
    (writer, thread)
}

/// Writes one memory; a failure is only logged, the run going on as before.
fn write(app: &tauri::AppHandle, key: &str, blueprint: &str, memory: &Memory) {
    let Some(files) = app.try_state::<PlayersFiles>() else {
        return;
    };
    let Some(store) = files.store() else { return };
    if let Err(error) = store.save_run_memory(key, blueprint, memory) {
        tauri_plugin_log::log::warn!("the memory of {key}'s run of {blueprint} is not written: {error}");
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn of(blueprint: &str) -> Of {
        ("294-2".to_owned(), blueprint.to_owned())
    }

    fn n(value: i64) -> Memory {
        Memory::from([("n".to_owned(), json!(value))])
    }

    #[test]
    fn a_first_change_is_written_at_once_and_a_burst_after_it_once_5_seconds_later() {
        let at = Instant::now();
        let mut throttle = Throttle::default();
        throttle.put(of("harvest"), n(1));
        assert_eq!(throttle.due(at), [(of("harvest"), n(1))]);
        throttle.put(of("harvest"), n(2));
        throttle.put(of("harvest"), n(3));
        assert_eq!(
            throttle.due(at + Duration::from_secs(4)),
            [],
            "within 5 s of the last write"
        );
        assert_eq!(throttle.next(), Some(at + EVERY));
        assert_eq!(
            throttle.due(at + EVERY),
            [(of("harvest"), n(3))],
            "the burst's last value only"
        );
        assert_eq!(throttle.next(), None, "nothing pending");
    }

    #[test]
    fn the_writer_writes_a_first_change_at_once_keeps_the_latest_and_ends_once_dropped() {
        let (sent, written) = mpsc::channel();
        let (writer, thread) = spawn(move |key, blueprint, memory| {
            let _ = sent.send((key.to_owned(), blueprint.to_owned(), memory.clone()));
        });
        writer.put(2, "harvest", &n(1));
        let first = written.recv_timeout(Duration::from_secs(5));
        assert_eq!(first.ok(), Some((key_of(2), "harvest".to_owned(), n(1))));
        writer.put(2, "harvest", &n(2));
        assert_eq!(
            writer.latest(&key_of(2), "harvest"),
            Some(n(2)),
            "held, not written yet"
        );
        assert_eq!(writer.latest(&key_of(2), "hunt"), None);
        drop(writer);
        let deadline = Instant::now() + Duration::from_secs(5);
        while !thread.is_finished() && Instant::now() < deadline {
            std::thread::yield_now();
        }
        assert!(thread.is_finished(), "the thread ends with its writer");
    }

    #[test]
    fn each_blueprint_is_written_on_its_own_clock() {
        let at = Instant::now();
        let mut throttle = Throttle::default();
        throttle.put(of("harvest"), n(1));
        throttle.due(at);
        throttle.put(of("harvest"), n(2));
        throttle.put(of("hunt"), n(9));
        assert_eq!(throttle.due(at + Duration::from_secs(1)), [(of("hunt"), n(9))]);
    }
}
