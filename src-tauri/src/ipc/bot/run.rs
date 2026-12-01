//! A character's run from its tab (step 4's R1b, `docs/play.md`): Play compiles the blueprint the character runs with
//! its settings and gives it to the character's actor, Pause and Stop tell it, and each change of its status goes to the
//! webview as [`RunChanged`]. The actors take each game connection's views from the game's `follow`.

use std::sync::{Arc, Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::Manager;
use tauri_specta::Event;

use super::memory::{self, MemoryWriter};
use crate::bot::run::actor::{Actors, Command, Remembered, Status, Told, Waiting};
use crate::bot::run::{Blocked, Nothing, Reason, Refused, Run};
use crate::bot::{self, Blueprint};
use crate::game::View;
use crate::ipc::shared::{PlayersFiles, Unfinished, blocking};
use crate::storage::played::key_of;
use crate::storage::runs::Memory;

/// The actors of the app, made at their first use, and the writer of their memory.
struct Running(Mutex<Actors>, MemoryWriter);

/// The app's actors: made the first time, each change told to the webview.
fn running(app: &tauri::AppHandle) -> tauri::State<'_, Running> {
    if app.try_state::<Running>().is_none() {
        let handle = app.clone();
        let told: Told = Arc::new(move |character, status| {
            let key = key_of(character);
            let status = RunStatus::from(status);
            let _ = RunChanged { key, status }.emit(&handle);
        });
        let handle = app.clone();
        let remembered: Remembered = Arc::new(move |character, blueprint, memory| {
            if let Some(running) = handle.try_state::<Running>() {
                running.1.put(character, blueprint, memory);
            }
        });
        let runtime = tauri::async_runtime::handle().inner().clone();
        let actors = Actors::new(runtime, Arc::new(Nothing), told, remembered);
        // Another thread may have made it meanwhile: `manage` then keeps the first, and this writer ends unused.
        app.manage(Running(Mutex::new(actors), memory::start(app)));
    }
    app.state::<Running>()
}

fn with<T>(app: &tauri::AppHandle, work: impl FnOnce(&mut Actors) -> T) -> T {
    let running = running(app);
    let mut actors = running.0.lock().unwrap_or_else(PoisonError::into_inner);
    work(&mut actors)
}

/// The view of game connection `connection` changed, `None` once it closed: the game's `follow` tells it.
pub(crate) fn seen(app: &tauri::AppHandle, connection: u32, view: Option<&View>) {
    with(app, |actors| actors.seen(connection, view));
}

/// A character's run changed.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct RunChanged {
    /// The character's file name, `<server>-<id>`.
    pub key: String,
    pub status: RunStatus,
}

/// A character's run and where it stands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct CharacterRun {
    pub key: String,
    pub status: RunStatus,
}

/// Where a character's run stands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum RunStatus {
    /// Never played since D3B started, or stopped.
    Stopped,
    /// Running; `waiting` says why it does nothing for now.
    Running {
        waiting: Option<RunWaiting>,
    },
    Paused,
    Finished,
    /// Blocked on `node` of `graph`, with its reason.
    Blocked {
        reason: BlockReason,
        graph: String,
        node: String,
    },
}

/// Why a running run does nothing for now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum RunWaiting {
    /// The character is not connected, or not chosen.
    Away,
    /// It fights, by hand.
    Fight,
}

/// Why a run blocked, each worded by the interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum BlockReason {
    /// An action or a function failed with this reason, nothing wired to its Failed.
    Failed { reason: String },
    /// A Block node's reason.
    Said { reason: String },
    /// Too many nodes in a row without waiting.
    WithoutPause,
    /// Calls too deep.
    TooDeep,
    /// A value that cannot be had, in the system's words.
    Fault { reason: String },
    /// The character died.
    Died,
    /// Running, nothing was sent to the game for 10 minutes (ADR 0022).
    NothingSent,
}

impl From<&Status> for RunStatus {
    fn from(status: &Status) -> Self {
        match status {
            Status::Stopped => Self::Stopped,
            Status::Running { waiting } => Self::Running {
                waiting: waiting.map(|waiting| match waiting {
                    Waiting::Away => RunWaiting::Away,
                    Waiting::Fight => RunWaiting::Fight,
                }),
            },
            Status::Paused => Self::Paused,
            Status::Finished => Self::Finished,
            Status::Blocked(Blocked { reason, graph, node }) => Self::Blocked {
                reason: BlockReason::from(reason),
                graph: graph.clone(),
                node: node.clone(),
            },
        }
    }
}

impl From<&Reason> for BlockReason {
    fn from(reason: &Reason) -> Self {
        match reason {
            Reason::Failed(reason) => Self::Failed { reason: reason.clone() },
            Reason::Said(reason) => Self::Said { reason: reason.clone() },
            Reason::WithoutPause => Self::WithoutPause,
            Reason::TooDeep => Self::TooDeep,
            Reason::Fault(fault) => Self::Fault {
                reason: fault.to_string(),
            },
            Reason::Died => Self::Died,
            Reason::NothingSent => Self::NothingSent,
        }
    }
}

/// Why Play did not start a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PlayError {
    NoSuchCharacter,
    NoFolder,
    /// The character runs no blueprint: the player chooses one first (the owner, 2026-11-30).
    NoBlueprint,
    /// Its blueprint is gone from the folder.
    NoSuchBlueprint,
    /// Its blueprint has problems, which the editor lists.
    Problems {
        count: u32,
    },
    NoStart,
    /// A kind of node this version cannot run yet.
    NotRunnable {
        kind_id: String,
    },
    /// A variable left without value.
    Unset {
        variable: String,
    },
    /// The character's actor takes no command now.
    Busy,
    /// The system could not read a file: its own words.
    NotRead {
        reason: String,
    },
}

impl Unfinished for PlayError {
    fn unfinished(reason: String) -> Self {
        Self::NotRead { reason }
    }
}

impl From<Refused> for PlayError {
    fn from(refused: Refused) -> Self {
        match refused {
            Refused::Problems(problems) => Self::Problems {
                count: u32::try_from(problems.len()).unwrap_or(u32::MAX),
            },
            Refused::NoStart => Self::NoStart,
            Refused::NotRunnable { kind } => Self::NotRunnable { kind_id: kind },
            Refused::Unset { variable } => Self::Unset { variable },
        }
    }
}

/// Why Pause or Stop was not told.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RunError {
    NoSuchCharacter,
    Busy,
}

/// The id of the character whose file name is `key`, `<server>-<id>`.
fn id_of(key: &str) -> Option<i64> {
    let (_, id) = key.split_once('-')?;
    let id = id.parse().ok()?;
    (key_of(id) == key).then_some(id)
}

/// The run of the character `key`: its blueprint, D3B's or mine, compiled with its settings.
fn compiled(files: &PlayersFiles, key: &str, latest: &dyn Fn(&str) -> Option<Memory>) -> Result<(i64, Run), PlayError> {
    let store = files.store().ok_or(PlayError::NoFolder)?;
    let character = store
        .played()
        .read
        .into_iter()
        .find(|character| character.key() == key)
        .ok_or(PlayError::NoSuchCharacter)?;
    let id = character.blueprint.as_deref().ok_or(PlayError::NoBlueprint)?;
    let blueprint: Blueprint = match bot::given().unwrap_or_default().into_iter().find(|it| it.id.0 == id) {
        Some(given) => given,
        None => store.read_blueprint(id).map_err(|error| match error {
            crate::storage::StorageError::NoSuchBlueprint { .. } => PlayError::NoSuchBlueprint,
            error => PlayError::NotRead {
                reason: error.to_string(),
            },
        })?,
    };
    // What the character remembers of this blueprint (the owner, 2026-12-01): the last memory told, which the writer
    // may hold for a few seconds yet, else its runs' file.
    let memory = match latest(id) {
        Some(latest) => latest,
        None => store.run_memory(key, id).map_err(|error| PlayError::NotRead {
            reason: error.to_string(),
        })?,
    };
    let run = Run::new(&blueprint, &character.settings, &memory)?;
    Ok((character.id, run))
}

/// Play on the character `key`'s tab: resumes its paused run, or starts its blueprint when none is under way. A run
/// under way or paused keeps its copy, so its blueprint is read only to start one (the owner, 2026-11-30).
#[tauri::command]
#[specta::specta]
pub async fn play_character(app: tauri::AppHandle, key: String) -> Result<(), PlayError> {
    let character = id_of(&key).ok_or(PlayError::NoSuchCharacter)?;
    let run = if with(&app, |actors| actors.under_way(character)) {
        None
    } else {
        let reading = app.clone();
        let (_, run) = blocking(move || {
            let latest = |blueprint: &str| reading.try_state::<Running>()?.1.latest(&key, blueprint);
            compiled(&reading.state::<PlayersFiles>(), &key, &latest)
        })
        .await?;
        Some(Box::new(run))
    };
    with(&app, |actors| actors.command(character, Command::Play(run))).map_err(|_| PlayError::Busy)
}

/// Tells the character `key`'s run `command`.
fn tell(app: &tauri::AppHandle, key: &str, command: Command) -> Result<(), RunError> {
    let character = id_of(key).ok_or(RunError::NoSuchCharacter)?;
    with(app, |actors| actors.command(character, command)).map_err(|_| RunError::Busy)
}

/// Pause on the character `key`'s tab: the node at work starts over at Play.
#[tauri::command]
#[specta::specta]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri hands commands their arguments by value"
)]
pub fn pause_character(app: tauri::AppHandle, key: String) -> Result<(), RunError> {
    tell(&app, &key, Command::Pause)
}

/// Stop on the character `key`'s tab: the next Play starts from On start.
#[tauri::command]
#[specta::specta]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri hands commands their arguments by value"
)]
pub fn stop_character(app: tauri::AppHandle, key: String) -> Result<(), RunError> {
    tell(&app, &key, Command::Stop)
}

/// Each character's run told since D3B started, for a tab opened after.
#[tauri::command]
#[specta::specta]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri hands commands their arguments by value"
)]
pub fn character_runs(app: tauri::AppHandle) -> Vec<CharacterRun> {
    with(&app, |actors| actors.statuses())
        .iter()
        .map(|(character, status)| CharacterRun {
            key: key_of(*character),
            status: RunStatus::from(status),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_reads_back_its_characters_id_and_nothing_else() {
        let id = (123_456_789 << 16) | 0x2A;
        assert_eq!(id_of(&key_of(id)), Some(id));
        assert_eq!(id_of("42"), None, "no dash");
        assert_eq!(id_of("41-x"), None, "no id");
        assert_eq!(id_of(&format!("41-{id}")), None, "another server than the id's");
    }

    #[test]
    fn a_blocked_status_carries_its_reason_and_node() {
        let status = Status::Blocked(Blocked {
            reason: Reason::NothingSent,
            graph: "events".to_owned(),
            node: "it".to_owned(),
        });
        assert_eq!(
            RunStatus::from(&status),
            RunStatus::Blocked {
                reason: BlockReason::NothingSent,
                graph: "events".to_owned(),
                node: "it".to_owned(),
            }
        );
        let waiting = Status::Running {
            waiting: Some(Waiting::Fight),
        };
        assert_eq!(
            RunStatus::from(&waiting),
            RunStatus::Running {
                waiting: Some(RunWaiting::Fight)
            }
        );
    }

    use crate::storage::Store;
    use crate::storage::played::{Played, SCHEMA};
    use crate::storage::tests::Folder;

    const ID: i64 = 0x9e_447f_0126;

    fn kalyx(blueprint: Option<&str>) -> Played {
        Played {
            schema: SCHEMA,
            id: ID,
            name: "Kalyx".into(),
            level: 54,
            breed: 8,
            sex: None,
            last_seen: 1,
            map_id: None,
            blueprint: blueprint.map(str::to_owned),
            settings: std::collections::BTreeMap::new(),
            blueprint_version: None,
            dropped: Vec::new(),
        }
    }

    /// The player's files in `folder`, holding Kalyx running `blueprint`.
    fn files(folder: &Folder, blueprint: Option<&str>) -> PlayersFiles {
        let store = Store::new(folder.path().to_path_buf());
        store
            .remember(&kalyx(blueprint))
            .unwrap_or_else(|error| panic!("{error}"));
        PlayersFiles::new(Some(store))
    }

    fn refused(files: &PlayersFiles, key: &str) -> Option<PlayError> {
        compiled(files, key, &|_| None).err()
    }

    #[test]
    fn play_refuses_a_character_with_no_blueprint_chosen() {
        let folder = Folder::new("play-no-blueprint");
        assert_eq!(
            refused(&files(&folder, None), &key_of(ID)),
            Some(PlayError::NoBlueprint)
        );
    }

    #[test]
    fn play_refuses_no_folder_an_unknown_character_and_a_blueprint_gone() {
        assert_eq!(
            refused(&PlayersFiles::new(None), &key_of(ID)),
            Some(PlayError::NoFolder)
        );
        let folder = Folder::new("play-unknown");
        let files = files(&folder, Some("gone"));
        assert_eq!(refused(&files, &key_of(ID + 1)), Some(PlayError::NoSuchCharacter));
        assert_eq!(refused(&files, &key_of(ID)), Some(PlayError::NoSuchBlueprint));
    }

    #[test]
    fn play_compiles_my_blueprint_with_the_characters_settings() {
        let folder = Folder::new("play-mine");
        let files = files(&folder, Some("mine"));
        let blueprint = bot::read(
            r#"{"schema": 1, "id": "mine", "name": "Mine", "version": 1, "graphs": [{"id": "events", "name": "Events",
  "nodes": [{"id": "start", "kind": "on_start"}, {"id": "end", "kind": "finish"}],
  "wires": [{"from": ["start", "then"], "to": ["end", "run"]}]}]}"#,
        )
        .unwrap_or_else(|error| panic!("{error}"));
        let store = files.store().unwrap_or_else(|| panic!("a folder"));
        store
            .save_blueprint(&blueprint)
            .unwrap_or_else(|error| panic!("{error}"));
        let compiled = compiled(&files, &key_of(ID), &|_| None);
        assert!(matches!(compiled, Ok((ID, _))), "{:?}", compiled.err());
    }

    #[test]
    fn play_starts_with_what_the_character_remembers_of_its_blueprint() {
        let folder = Folder::new("play-memory");
        let files = files(&folder, Some("mine"));
        let blueprint = bot::read(
            r#"{"schema": 1, "id": "mine", "name": "Mine", "version": 1,
  "variables": [{"id": "n", "name": "N", "type": "number", "default": 0, "memory": true}],
  "graphs": [{"id": "events", "name": "Events",
  "nodes": [{"id": "start", "kind": "on_start"}, {"id": "end", "kind": "finish"}],
  "wires": [{"from": ["start", "then"], "to": ["end", "run"]}]}]}"#,
        )
        .unwrap_or_else(|error| panic!("{error}"));
        let store = files.store().unwrap_or_else(|| panic!("a folder"));
        store
            .save_blueprint(&blueprint)
            .unwrap_or_else(|error| panic!("{error}"));
        let remembered = std::collections::BTreeMap::from([("n".to_owned(), serde_json::json!(7))]);
        store
            .save_run_memory(&key_of(ID), "mine", &remembered)
            .unwrap_or_else(|error| panic!("{error}"));
        let (_, mut run) = compiled(&files, &key_of(ID), &|_| None).unwrap_or_else(|error| panic!("{error:?}"));
        assert_eq!(run.memory().0, remembered);
        assert_eq!(run.blueprint(), "mine");
        // A newer memory the writer still holds wins over the file's.
        let held = std::collections::BTreeMap::from([("n".to_owned(), serde_json::json!(8))]);
        let latest = |blueprint: &str| (blueprint == "mine").then(|| held.clone());
        let (_, mut run) = compiled(&files, &key_of(ID), &latest).unwrap_or_else(|error| panic!("{error:?}"));
        assert_eq!(run.memory().0, held);
    }

    #[test]
    fn play_refuses_a_memory_file_it_cannot_read() {
        let folder = Folder::new("play-memory-kept");
        let files = files(&folder, Some("automatic-harvest"));
        std::fs::create_dir_all(folder.path().join("runs")).unwrap_or_else(|error| panic!("{error}"));
        std::fs::write(folder.path().join(format!("runs/{}.json", key_of(ID))), "not json")
            .unwrap_or_else(|error| panic!("{error}"));
        assert!(matches!(refused(&files, &key_of(ID)), Some(PlayError::NotRead { .. })));
    }

    #[test]
    fn play_finds_d3bs_own_blueprints() {
        let folder = Folder::new("play-given");
        let found = refused(&files(&folder, Some("automatic-harvest")), &key_of(ID));
        assert!(
            !matches!(
                found,
                Some(PlayError::NoSuchBlueprint | PlayError::NoBlueprint | PlayError::NotRead { .. })
            ),
            "{found:?}"
        );
    }

    #[test]
    fn a_blueprint_refused_says_why() {
        assert_eq!(PlayError::from(Refused::NoStart), PlayError::NoStart);
        assert_eq!(
            PlayError::from(Refused::Unset {
                variable: "zone".to_owned()
            }),
            PlayError::Unset {
                variable: "zone".to_owned()
            }
        );
    }
}
