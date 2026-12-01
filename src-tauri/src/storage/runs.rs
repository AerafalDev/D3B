//! What a character's runs remember (`docs/bot.md`, "Storage"; the owner, 2026-12-01): `runs/<server>-<id>.json`, the
//! bot's own file beside the character's, holding the memory variables of each blueprint the character ran, so that
//! going back to a blueprint finds its values again and a restart of D3B keeps them. Written whole, as every file of
//! the player's folder; one that does not read is never written over (ADR 0015).

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::atomic;
use super::store::{StorageError, Store, Why};

/// The folder of the runs' files, in the player's folder.
const RUNS: &str = "runs";

/// The `schema` of a run's file this version writes.
const SCHEMA: u32 = 1;

/// A memory: each memory variable's value, by its id.
pub(crate) type Memory = BTreeMap<String, Value>;

/// A character's runs, as its file holds them.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Runs {
    schema: u32,
    /// The memory of each blueprint the character ran, by the blueprint's id.
    memory: BTreeMap<String, Memory>,
}

impl Store {
    /// The file of the character `key`'s runs; a key that is not `<server>-<id>` names none, so that a key from the
    /// webview never names a path elsewhere.
    fn runs_path(&self, key: &str) -> Result<PathBuf, StorageError> {
        let shaped = key
            .split_once('-')
            .is_some_and(|(server, id)| [server, id].iter().all(|part| part.parse::<u64>().is_ok()));
        if !shaped {
            return Err(StorageError::NoSuchCharacter { key: key.to_owned() });
        }
        Ok(self.root().join(RUNS).join(format!("{key}.json")))
    }

    /// What the character `key` remembers of `blueprint`: none when it never ran it, or why its file does not read.
    pub(crate) fn run_memory(&self, key: &str, blueprint: &str) -> Result<Memory, StorageError> {
        let path = self.runs_path(key)?;
        let runs = read(&path).map_err(|why| kept(path, why))?;
        Ok(runs.memory.get(blueprint).cloned().unwrap_or_default())
    }

    /// Writes `memory` as what the character `key` remembers of `blueprint`, the other blueprints' kept, unless its file
    /// does not read as this version's.
    pub(crate) fn save_run_memory(&self, key: &str, blueprint: &str, memory: &Memory) -> Result<(), StorageError> {
        let path = self.runs_path(key)?;
        let _writing = self.lock();
        let mut runs = read(&path).map_err(|why| kept(path.clone(), why))?;
        runs.schema = SCHEMA;
        runs.memory.insert(blueprint.to_owned(), memory.clone());
        // Plain maps of JSON values always serialize.
        let mut text = serde_json::to_string_pretty(&runs).unwrap_or_else(|error| unreachable!("{error}"));
        text.push('\n');
        let folder = self.root().join(RUNS);
        let written = std::fs::create_dir_all(&folder).and_then(|()| atomic::write(&path, text.as_bytes()));
        written.map_err(|source| StorageError::Write { path, source })
    }
}

fn kept(path: PathBuf, why: Why) -> StorageError {
    match why {
        Why::Unreadable(source) => StorageError::Unreadable { path, source },
        why => StorageError::Kept { path, why },
    }
}

/// The runs a file holds; none when there is no file yet.
fn read(path: &Path) -> Result<Runs, Why> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Runs::default()),
        Err(error) => return Err(Why::Unreadable(error)),
    };
    let text = String::from_utf8(bytes).map_err(|_| Why::NotText)?;
    let value: Value = serde_json::from_str(&text).map_err(|error| Why::NotARun(error.to_string()))?;
    match value.get("schema").and_then(Value::as_u64) {
        Some(found) if found > u64::from(SCHEMA) => return Err(Why::NewerRun { found }),
        Some(found) if found >= 1 => {}
        _ => return Err(Why::NotARun(format!("its schema must be 1 to {SCHEMA}"))),
    }
    serde_json::from_str(&text).map_err(|error| Why::NotARun(error.to_string()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::storage::tests::Folder;

    const KEY: &str = "294-679681556774";

    fn memory(n: i64) -> Memory {
        Memory::from([("n".to_owned(), json!(n))])
    }

    #[test]
    fn a_character_that_never_ran_remembers_nothing() {
        let folder = Folder::new("runs-none");
        let store = Store::new(folder.path().to_path_buf());
        assert_eq!(store.run_memory(KEY, "harvest").ok(), Some(Memory::new()));
    }

    #[test]
    fn each_blueprint_keeps_its_own_memory() {
        let folder = Folder::new("runs-each");
        let store = Store::new(folder.path().to_path_buf());
        let save = |blueprint: &str, n: i64| {
            store
                .save_run_memory(KEY, blueprint, &memory(n))
                .unwrap_or_else(|error| panic!("{error}"));
        };
        save("harvest", 3);
        save("hunt", 9);
        save("harvest", 4);
        assert_eq!(store.run_memory(KEY, "harvest").ok(), Some(memory(4)));
        assert_eq!(store.run_memory(KEY, "hunt").ok(), Some(memory(9)));
        assert!(folder.path().join(format!("runs/{KEY}.json")).exists());
    }

    #[test]
    fn a_file_that_does_not_read_is_reported_and_never_written_over() {
        for (text, why) in [
            ("{\"schema\": 2, \"memory\": {}}", "written by a newer D3B: schema 2"),
            ("not json", "not a run's memory"),
            ("{\"schema\": 1, \"memory\": {}, \"other\": 1}", "not a run's memory"),
        ] {
            let folder = Folder::new("runs-kept");
            let store = Store::new(folder.path().to_path_buf());
            let path = folder.path().join(format!("runs/{KEY}.json"));
            std::fs::create_dir_all(folder.path().join("runs")).unwrap_or_else(|error| panic!("{error}"));
            std::fs::write(&path, text).unwrap_or_else(|error| panic!("{error}"));
            let read = store
                .run_memory(KEY, "harvest")
                .map(|_| ())
                .map_err(|error| error.to_string());
            assert!(
                read.as_ref().is_err_and(|error| error.contains(why)),
                "{text}: {read:?}"
            );
            assert!(store.save_run_memory(KEY, "harvest", &memory(1)).is_err());
            assert_eq!(
                std::fs::read_to_string(&path).unwrap_or_default(),
                text,
                "never written over"
            );
        }
    }

    #[test]
    fn a_key_that_is_not_a_characters_names_no_file() {
        let folder = Folder::new("runs-key");
        let store = Store::new(folder.path().to_path_buf());
        for key in ["../settings", "294", "a-1"] {
            let read = store.run_memory(key, "harvest");
            assert!(matches!(read, Err(StorageError::NoSuchCharacter { .. })), "{key}");
            assert!(store.save_run_memory(key, "harvest", &memory(1)).is_err(), "{key}");
        }
    }
}
