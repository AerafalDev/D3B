//! A bug report (B9c; the owner, 2026-12-01): one `.d3breport` file, a versioned JSON, written where the player chooses
//! from the History's header and handed to the maintainers on Discord. It holds what a maintainer needs to replay a
//! run: the character's History of the last 24 hours, the app's version, the system, the game data's build, and the
//! blueprint the run plays with its settings and what it remembers. A zip comes with the cleaned capture (`main`'s
//! D410), when the game workstream brings it; the player's own message comes with a direct send (D411).

use serde::Serialize;
use specta::Type;
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

use super::history::{self, HistoryEntry, HistoryError};
use super::run::{self, PlayedCopy};
use crate::bot::Blueprint;
use crate::ipc::shared::{LoadedData, PlayersFiles, Unfinished, blocking};
use crate::storage;
use crate::storage::runs::Memory;

/// A report's file extension.
const EXTENSION: &str = "d3breport";

/// The report's format, raised at each change a reader must know.
const FORMAT: u32 = 1;

/// A bug report, as its file holds it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BugReport {
    format: u32,
    /// When it was made, in milliseconds since 1970.
    at: u64,
    app: AppPart,
    /// The character's file name, `<server>-<id>`: its number, never its name.
    character: String,
    /// The blueprint the character plays, or would play at its next Play; none when it has none.
    run: Option<RunPart>,
    /// Its History of the last 24 hours, oldest first.
    history: Vec<HistoryEntry>,
}

/// What the app is and where it runs.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppPart {
    version: String,
    /// `windows`, `macos` or `linux`.
    os: String,
    /// `x86_64` or `aarch64`.
    arch: String,
    /// The client build whose data is packed in the app.
    game_build: Option<String>,
}

impl AppPart {
    fn of(data: &LoadedData) -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            os: std::env::consts::OS.to_owned(),
            arch: std::env::consts::ARCH.to_owned(),
            game_build: data.0.as_ref().ok().map(|data| data.manifest.build.clone()),
        }
    }
}

/// The blueprint of a report.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RunPart {
    /// Whether it is the copy the run plays until Stop, under way, paused, finished or blocked, which the player may
    /// have edited since; else the blueprint the character runs as its files hold it.
    kept_by_run: bool,
    blueprint: Blueprint,
    settings: Memory,
    /// Its memory variables' values.
    memory: Memory,
}

/// Why a bug report was not saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ReportError {
    NoSuchCharacter,
    NoFolder,
    /// The system could not read the History or write the file: its own words.
    NotSaved {
        reason: String,
    },
    /// The name typed without its extension, which D3B adds, names a file already there: the dialog asked nothing.
    Exists {
        file: String,
    },
}

impl Unfinished for ReportError {
    fn unfinished(reason: String) -> Self {
        Self::NotSaved { reason }
    }
}

impl From<HistoryError> for ReportError {
    fn from(error: HistoryError) -> Self {
        match error {
            HistoryError::NoSuchCharacter => Self::NoSuchCharacter,
            HistoryError::NoFolder => Self::NoFolder,
            HistoryError::NotRead { reason } => Self::NotSaved { reason },
        }
    }
}

/// The character `key`'s report at `now`: `playing` is the copy its run holds until Stop.
fn report(
    files: &PlayersFiles,
    key: &str,
    now: u64,
    app: AppPart,
    playing: Option<PlayedCopy>,
    latest: &dyn Fn(&str) -> Option<Memory>,
) -> Result<BugReport, ReportError> {
    let history = history::read(files, key, now)?;
    let kept_by_run = playing.is_some();
    // A blueprint gone or not chosen leaves the report without one: the History is what it cannot go without.
    let copy = playing.or_else(|| {
        run::chosen(files, key).ok().map(|(character, blueprint)| PlayedCopy {
            blueprint,
            settings: character.settings,
        })
    });
    let run = copy.map(|copy| {
        let memory = run::remembered(files, key, &copy.blueprint.id.0, latest).unwrap_or_default();
        RunPart {
            kept_by_run,
            blueprint: copy.blueprint,
            settings: copy.settings,
            memory,
        }
    });
    Ok(BugReport {
        format: FORMAT,
        at: now,
        app,
        character: key.to_owned(),
        run,
        history,
    })
}

/// The report's text: indented, ending with a new line.
fn text(report: &BugReport) -> String {
    // A report is strings, numbers and maps with string keys: nothing serde_json can refuse.
    let mut text = serde_json::to_string_pretty(report).unwrap_or_else(|error| unreachable!("{error}"));
    text.push('\n');
    text
}

/// The name offered in the save dialog: the character and the day, so that several reports sort by when.
fn file_name(key: &str, now: u64) -> String {
    let day = storage::journal::day(now);
    format!("d3b-{key}-{day}.{EXTENSION}")
}

/// Saves the character `key`'s bug report where the player chooses in the system's save dialog; the file's path, or
/// none when the dialog was cancelled.
#[tauri::command]
#[specta::specta]
pub async fn save_bug_report(window: tauri::Window, key: String) -> Result<Option<String>, ReportError> {
    let app = window.app_handle().clone();
    let playing = run::playing(&app, &key);
    blocking(move || {
        let now = history::now();
        let latest = |blueprint: &str| run::latest(&app, &key, blueprint);
        let made = report(
            &app.state::<PlayersFiles>(),
            &key,
            now,
            AppPart::of(&app.state::<LoadedData>()),
            playing,
            &latest,
        )?;
        let chosen = window
            .dialog()
            .file()
            .set_parent(&window)
            .set_file_name(file_name(&key, now))
            .add_filter("D3B", &[EXTENSION])
            .blocking_save_file();
        let Some(mut path) = chosen.and_then(|chosen| chosen.into_path().ok()) else {
            return Ok(None);
        };
        if !path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION))
        {
            path.as_mut_os_string().push(format!(".{EXTENSION}"));
            if path.exists() {
                let file = path.file_name().map(|name| name.to_string_lossy().into_owned());
                return Err(ReportError::Exists {
                    file: file.unwrap_or_default(),
                });
            }
        }
        storage::write_whole(&path, text(&made).as_bytes()).map_err(|error| ReportError::NotSaved {
            reason: error.to_string(),
        })?;
        Ok(Some(path.display().to_string()))
    })
    .await
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::bot;
    use crate::storage::tests::Folder;
    use crate::storage::{CHARACTER_SCHEMA, Played, Store, key_of};

    const ID: i64 = 0x9e_447f_0126;
    const NOW: u64 = 1_796_119_200_000;

    fn app() -> AppPart {
        AppPart {
            version: "0.1.0".to_owned(),
            os: "windows".to_owned(),
            arch: "x86_64".to_owned(),
            game_build: Some("3.7.14.18".to_owned()),
        }
    }

    fn mine(version: u32) -> Blueprint {
        bot::read(&format!(
            r#"{{"schema": 1, "id": "mine", "name": "Mine", "version": {version}, "graphs": [{{"id": "events",
  "name": "Events", "nodes": [{{"id": "start", "kind": "on_start"}}]}}]}}"#
        ))
        .unwrap_or_else(|error| panic!("{error}"))
    }

    /// The player's files in `folder`: Kalyx, running `blueprint` with a setting, one Notify in its History, and
    /// version 1 of my blueprint `mine` with a memory.
    fn files(folder: &Folder, blueprint: Option<&str>) -> PlayersFiles {
        let store = Store::new(folder.path().to_path_buf());
        let kalyx = Played {
            schema: CHARACTER_SCHEMA,
            id: ID,
            name: "Kalyx".into(),
            level: 54,
            breed: 8,
            sex: None,
            last_seen: 1,
            map_id: None,
            blueprint: blueprint.map(str::to_owned),
            settings: BTreeMap::from([("zone".to_owned(), serde_json::json!("Astrub"))]),
            blueprint_version: None,
            dropped: Vec::new(),
        };
        let key = key_of(ID);
        let notice = serde_json::json!({"kind": "notice", "at": NOW - 1_000, "text": "Bank full"});
        let memory = BTreeMap::from([("rounds".to_owned(), serde_json::json!(3))]);
        let written = store
            .remember(&kalyx)
            .and_then(|()| store.append_journal(&key, NOW - 1_000, &notice))
            .and_then(|()| store.save_blueprint(&mine(1)))
            .and_then(|()| store.save_run_memory(&key, "mine", &memory));
        written.unwrap_or_else(|error| panic!("{error}"));
        PlayersFiles::new(Some(store))
    }

    fn made(files: &PlayersFiles, key: &str, playing: Option<PlayedCopy>) -> Result<BugReport, ReportError> {
        report(files, key, NOW, app(), playing, &|_| None)
    }

    #[test]
    fn holds_the_history_the_app_and_the_blueprint_the_character_runs_with_its_settings_and_memory() {
        let folder = Folder::new("report-chosen");
        let files = files(&folder, Some("mine"));
        let report = made(&files, &key_of(ID), None).unwrap_or_else(|error| panic!("{error:?}"));
        let read: serde_json::Value = serde_json::from_str(&text(&report)).unwrap_or_default();
        assert_eq!(read["format"], 1);
        assert_eq!(read["character"], key_of(ID));
        assert_eq!(read["app"]["gameBuild"], "3.7.14.18");
        assert_eq!(read["history"][0]["text"], "Bank full");
        assert_eq!(read["run"]["keptByRun"], false);
        assert_eq!(read["run"]["blueprint"]["id"], "mine");
        assert_eq!(read["run"]["settings"]["zone"], "Astrub");
        assert_eq!(read["run"]["memory"]["rounds"], 3);
    }

    #[test]
    fn holds_the_copy_a_run_kept_by_run_plays_rather_than_the_blueprint_edited_since() {
        let folder = Folder::new("report-playing");
        let files = files(&folder, Some("mine"));
        let playing = PlayedCopy {
            blueprint: mine(2),
            settings: BTreeMap::new(),
        };
        let made_now = made(&files, &key_of(ID), Some(playing)).unwrap_or_else(|error| panic!("{error:?}"));
        let run = made_now.run.unwrap_or_else(|| panic!("a run"));
        assert_eq!(
            (run.kept_by_run, run.blueprint.version.get(), run.settings.len()),
            (true, 2, 0)
        );
        let latest = |id: &str| (id == "mine").then(|| BTreeMap::from([("rounds".to_owned(), serde_json::json!(4))]));
        let told = report(&files, &key_of(ID), NOW, app(), None, &latest).unwrap_or_else(|error| panic!("{error:?}"));
        let memory = told.run.map(|run| run.memory).unwrap_or_default();
        assert_eq!(memory["rounds"], 4, "the memory told, not yet written");
    }

    #[test]
    fn is_made_without_a_blueprint_when_none_is_chosen_or_it_is_gone() {
        for (blueprint, name) in [(None, "report-none"), (Some("gone"), "report-gone")] {
            let folder = Folder::new(name);
            let report =
                made(&files(&folder, blueprint), &key_of(ID), None).unwrap_or_else(|error| panic!("{error:?}"));
            assert!(report.run.is_none(), "{blueprint:?}");
            assert_eq!(report.history.len(), 1, "{blueprint:?}");
        }
    }

    #[test]
    fn names_the_character_by_its_number_never_by_its_name() {
        let folder = Folder::new("report-name");
        let report = made(&files(&folder, Some("mine")), &key_of(ID), None).unwrap_or_else(|error| panic!("{error:?}"));
        assert!(!text(&report).contains("Kalyx"));
    }

    #[test]
    fn refuses_no_folder_and_a_key_that_is_not_a_characters() {
        assert_eq!(
            made(&PlayersFiles::new(None), &key_of(ID), None).err(),
            Some(ReportError::NoFolder)
        );
        let folder = Folder::new("report-key");
        assert_eq!(
            made(&files(&folder, None), "../x", None).err(),
            Some(ReportError::NoSuchCharacter)
        );
    }

    #[test]
    fn offers_a_file_named_after_the_character_and_the_day() {
        assert_eq!(file_name("294-2", NOW), "d3b-294-2-2026-12-01.d3breport");
    }
}
