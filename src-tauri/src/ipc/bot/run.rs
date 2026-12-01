//! A character's run from its tab (step 4's R1b, `docs/play.md`): Play compiles the blueprint the character runs with
//! its settings and gives it to the character's actor, Pause and Stop tell it, and each change of its status goes to the
//! webview as [`RunChanged`]. The actors take each game connection's views from the game's `follow`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::Manager;
use tauri_specta::Event;

use super::history::{self, HistoryEntry, JournalWriter};
use super::memory::{self, MemoryWriter};
use crate::bot::run::actor::{Actors, Command, Doing, Noticed, Remembered, Status, Told, Waiting};
use crate::bot::run::{Blocked, Nothing, Reason, Refused, Run};
use crate::bot::{self, Blueprint};
use crate::game::View;
use crate::ipc::shared::{PlayersFiles, Unfinished, blocking};
use crate::storage::played::{Played, key_of};
use crate::storage::runs::Memory;

/// The actors of the app, made at their first use, the writers of their memory and their History, and the copy each
/// character's last Play started, by its key, for a bug report.
struct Running(
    Mutex<Actors>,
    MemoryWriter,
    JournalWriter,
    Mutex<HashMap<String, PlayedCopy>>,
);

/// The blueprint a run plays and the settings it was compiled with, as Play read them.
#[derive(Debug, Clone)]
pub(super) struct PlayedCopy {
    pub(super) blueprint: Blueprint,
    pub(super) settings: Memory,
}

/// The app's actors: made the first time, each change told to the webview.
fn running(app: &tauri::AppHandle) -> tauri::State<'_, Running> {
    if app.try_state::<Running>().is_none() {
        let handle = app.clone();
        let told: Told = Arc::new(move |character, report| {
            let key = key_of(character);
            let clock = Clock::now();
            let status = RunStatus::of(&report.status, report.doing.as_ref(), &clock);
            let blueprint = report.blueprint.clone();
            if let Some(running) = handle.try_state::<Running>() {
                let entry = HistoryEntry::Run {
                    at: clock.wall,
                    status: status.clone(),
                    blueprint: blueprint.clone(),
                };
                running.2.add(&handle, &key, vec![entry]);
            }
            let _ = RunChanged { key, status, blueprint }.emit(&handle);
        });
        let handle = app.clone();
        let noticed: Noticed = Arc::new(move |character, notices| {
            if let Some(running) = handle.try_state::<Running>() {
                let clock = Clock::now();
                let entries = notices
                    .iter()
                    .map(|notice| HistoryEntry::Notice {
                        at: clock.wall(notice.at),
                        text: notice.text.clone(),
                    })
                    .collect();
                running.2.add(&handle, &key_of(character), entries);
            }
        });
        let handle = app.clone();
        let remembered: Remembered = Arc::new(move |character, blueprint, memory| {
            if let Some(running) = handle.try_state::<Running>() {
                running.1.put(character, blueprint, memory);
            }
        });
        let runtime = tauri::async_runtime::handle().inner().clone();
        let actors = Actors::new(runtime, Arc::new(Nothing), told, remembered, noticed);
        // Another thread may have made it meanwhile: `manage` then keeps the first, and these writers end unused.
        app.manage(Running(
            Mutex::new(actors),
            memory::start(app),
            history::start(app),
            Mutex::default(),
        ));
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
    /// The blueprint the run keeps its copy of; none without a run.
    pub blueprint: Option<String>,
}

/// A character's run and where it stands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct CharacterRun {
    pub key: String,
    pub status: RunStatus,
    pub blueprint: Option<String>,
}

/// Where a character's run stands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum RunStatus {
    /// Never played since D3B started, or stopped.
    Stopped,
    /// Running; `waiting` says why it does nothing for now, `doing` what it does when it does (B9).
    Running {
        waiting: Option<RunWaiting>,
        doing: Option<RunDoing>,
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

/// What a running run does now, which the status line's second line says (B9, the owner, 2026-12-01).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RunDoing {
    /// The blueprint the run keeps its copy of, which names the node.
    pub blueprint: String,
    pub graph: String,
    pub node: String,
    /// When the flow reached the node, in milliseconds since 1970.
    pub since: f64,
    /// The latest moment it waits until, in milliseconds since 1970, when it waits on the clock.
    pub until: Option<f64>,
}

/// Now on both clocks, to say a run's moments as the wall clock reads them.
struct Clock {
    at: Instant,
    /// Milliseconds since 1970.
    wall: f64,
}

impl Clock {
    fn now() -> Self {
        let since = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        Self {
            at: Instant::now(),
            wall: since.as_secs_f64() * 1_000.0,
        }
    }

    /// `moment` in milliseconds since 1970, before or after now.
    fn wall(&self, moment: Instant) -> f64 {
        match moment.checked_duration_since(self.at) {
            Some(after) => self.wall + after.as_secs_f64() * 1_000.0,
            None => self.wall - self.at.saturating_duration_since(moment).as_secs_f64() * 1_000.0,
        }
    }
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

impl RunStatus {
    /// `status` as the webview reads it, with what it does, its moments read on `clock`.
    fn of(status: &Status, doing: Option<&Doing>, clock: &Clock) -> Self {
        match status {
            Status::Stopped => Self::Stopped,
            Status::Running { waiting } => Self::Running {
                waiting: waiting.map(|waiting| match waiting {
                    Waiting::Away => RunWaiting::Away,
                    Waiting::Fight => RunWaiting::Fight,
                }),
                doing: doing.map(|doing| RunDoing {
                    blueprint: doing.blueprint.clone(),
                    graph: doing.graph.clone(),
                    node: doing.node.clone(),
                    since: clock.wall(doing.since),
                    until: doing.until.map(|until| clock.wall(until)),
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

/// The character `key` and the blueprint it runs, D3B's or mine, as its files hold them now.
pub(super) fn chosen(files: &PlayersFiles, key: &str) -> Result<(Played, Blueprint), PlayError> {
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
    Ok((character, blueprint))
}

/// What the character `key` remembers of the blueprint `id`: the last memory told, which the writer may hold for a few
/// seconds yet, else its runs' file.
pub(super) fn remembered(
    files: &PlayersFiles,
    key: &str,
    id: &str,
    latest: &dyn Fn(&str) -> Option<Memory>,
) -> Result<Memory, PlayError> {
    let store = files.store().ok_or(PlayError::NoFolder)?;
    match latest(id) {
        Some(latest) => Ok(latest),
        None => store.run_memory(key, id).map_err(|error| PlayError::NotRead {
            reason: error.to_string(),
        }),
    }
}

/// The run of the character `key`: its blueprint, D3B's or mine, compiled with its settings and what it remembers
/// (the owner, 2026-12-01), with the copy it plays.
fn compiled(
    files: &PlayersFiles,
    key: &str,
    latest: &dyn Fn(&str) -> Option<Memory>,
) -> Result<(i64, Run, PlayedCopy), PlayError> {
    let (character, blueprint) = chosen(files, key)?;
    let memory = remembered(files, key, &blueprint.id.0, latest)?;
    let run = Run::new(&blueprint, &character.settings, &memory)?;
    let copy = PlayedCopy {
        blueprint,
        settings: character.settings,
    };
    Ok((character.id, run, copy))
}

/// The copy Play kept, while the run last told `status` still holds it: under way, paused, waiting, finished or
/// blocked, until Stop (the owner, 2026-11-30). A blocked run is the one a bug report is most often about.
fn kept(status: Option<&Status>, copy: Option<&PlayedCopy>) -> Option<PlayedCopy> {
    match status {
        None | Some(Status::Stopped) => None,
        Some(_) => copy.cloned(),
    }
}

/// The copy the character `key`'s run plays, while it holds one.
pub(super) fn playing(app: &tauri::AppHandle, key: &str) -> Option<PlayedCopy> {
    let character = id_of(key)?;
    let statuses = with(app, |actors| actors.statuses());
    let status = statuses
        .iter()
        .find(|(told, _)| *told == character)
        .map(|(_, report)| &report.status);
    let running = running(app);
    let copies = running.3.lock().unwrap_or_else(PoisonError::into_inner);
    kept(status, copies.get(key))
}

/// The last memory the character `key` told of the blueprint `id`, which the writer may not have written yet.
pub(super) fn latest(app: &tauri::AppHandle, key: &str, id: &str) -> Option<Memory> {
    app.try_state::<Running>()?.1.latest(key, id)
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
        let read = key.clone();
        let (_, run, copy) = blocking(move || {
            let latest = |blueprint: &str| latest(&reading, &read, blueprint);
            compiled(&reading.state::<PlayersFiles>(), &read, &latest)
        })
        .await?;
        let running = running(&app);
        running
            .3
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key, copy);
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
    let clock = Clock::now();
    with(&app, |actors| actors.statuses())
        .iter()
        .map(|(character, report)| CharacterRun {
            key: key_of(*character),
            status: RunStatus::of(&report.status, report.doing.as_ref(), &clock),
            blueprint: report.blueprint.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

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
        let clock = Clock::now();
        assert_eq!(
            RunStatus::of(&status, None, &clock),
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
            RunStatus::of(&waiting, None, &clock),
            RunStatus::Running {
                waiting: Some(RunWaiting::Fight),
                doing: None,
            }
        );
    }

    #[test]
    fn what_a_run_does_reads_its_moments_on_the_wall_clock() {
        let clock = Clock::now();
        let doing = Doing {
            blueprint: "harvest".to_owned(),
            graph: "events".to_owned(),
            node: "until".to_owned(),
            since: clock.at.checked_sub(Duration::from_secs(60)).unwrap_or(clock.at),
            until: Some(clock.at + Duration::from_secs(30)),
        };
        let running = Status::Running { waiting: None };
        let RunStatus::Running { doing: Some(read), .. } = RunStatus::of(&running, Some(&doing), &clock) else {
            panic!("a running status with what it does");
        };
        assert_eq!((read.blueprint.as_str(), read.node.as_str()), ("harvest", "until"));
        assert!((read.since - (clock.wall - 60_000.0)).abs() < 1.0, "{}", read.since);
        assert!(
            read.until
                .is_some_and(|until| (until - (clock.wall + 30_000.0)).abs() < 1.0)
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
        assert!(matches!(compiled, Ok((ID, _, _))), "{:?}", compiled.err());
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
        let (_, mut run, _) = compiled(&files, &key_of(ID), &|_| None).unwrap_or_else(|error| panic!("{error:?}"));
        assert_eq!(run.memory().0, remembered);
        assert_eq!(run.blueprint(), "mine");
        // A newer memory the writer still holds wins over the file's.
        let held = std::collections::BTreeMap::from([("n".to_owned(), serde_json::json!(8))]);
        let latest = |blueprint: &str| (blueprint == "mine").then(|| held.clone());
        let (_, mut run, _) = compiled(&files, &key_of(ID), &latest).unwrap_or_else(|error| panic!("{error:?}"));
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
    fn the_copy_play_kept_is_the_runs_until_stop_blocked_and_finished_too() {
        let folder = Folder::new("play-kept");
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
        let (_, _, copy) = compiled(&files, &key_of(ID), &|_| None).unwrap_or_else(|error| panic!("{error:?}"));
        assert_eq!(copy.blueprint, blueprint, "Play keeps the blueprint it compiled");
        let blocked = Status::Blocked(Blocked {
            reason: Reason::NothingSent,
            graph: "events".to_owned(),
            node: "end".to_owned(),
        });
        let holding = [
            Status::Running { waiting: None },
            Status::Paused,
            Status::Finished,
            blocked,
        ];
        for status in &holding {
            assert!(kept(Some(status), Some(&copy)).is_some(), "{status:?}");
        }
        assert!(kept(Some(&Status::Stopped), Some(&copy)).is_none(), "stopped");
        assert!(kept(None, Some(&copy)).is_none(), "never played");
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
