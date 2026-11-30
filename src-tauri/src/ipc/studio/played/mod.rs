//! The characters played (`docs/bot.md`, "In the app"; the owner's choices of 2026-11-14): each remembered in the
//! player's folder as it is seen in game, listed with when it was last seen so the Characters view keeps it greyed
//! once its client is closed, and forgotten into the system's trash; with the blueprint each runs and its settings,
//! which `settings` changes and `update` brings to a given blueprint's new version.

pub(in crate::ipc) mod commands;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::Manager;
use tauri_specta::Event;

use crate::game::{Sex, Who};
use crate::ipc::game::character::{CharacterSex, Place, breed, place};
use crate::ipc::shared::Names;
use crate::ipc::shared::{LoadedData, PlayersFiles, Unfinished, blocking};
use crate::ipc::studio::blueprints::KeptFile;
use crate::storage::{Played, StorageError};

/// The one thread that writes the characters played, in the order they come, so the protocol's tasks never wait on
/// the disk or on the store's lock (`protocol::Observer` must never block). It ends with the app.
pub struct PlayedWriter(std::sync::mpsc::Sender<Played>);

/// Starts the writer of the characters played.
pub fn start_writer(handle: &tauri::AppHandle) -> PlayedWriter {
    let (sender, received) = std::sync::mpsc::channel::<Played>();
    let handle = handle.clone();
    std::thread::spawn(move || {
        for character in received {
            write(&handle, &character);
        }
    });
    PlayedWriter(sender)
}

/// The characters played changed: one was remembered or forgotten.
#[derive(Debug, Clone, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct PlayedChanged;

/// Hands `character` to the writer; returns at once.
pub(crate) fn remember(handle: &tauri::AppHandle, character: Played) {
    if let Some(writer) = handle.try_state::<PlayedWriter>() {
        let _ = writer.0.send(character);
    }
}

/// Writes `character` among the player's files and says so to the webview; a failure is only logged, the game going on
/// as before.
fn write(handle: &tauri::AppHandle, character: &Played) {
    let Some(files) = handle.try_state::<PlayersFiles>() else {
        return;
    };
    let Some(store) = files.store() else { return };
    match store.remember(character) {
        Ok(()) => {
            let _ = PlayedChanged.emit(handle);
        }
        Err(error) => tauri_plugin_log::log::warn!("the character {} is not remembered: {error}", character.name),
    }
}

/// A character played, as the Characters view lists it.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PlayedCharacter {
    /// Its file's name: `<server>-<id>`, also its connection's view's `key`.
    pub key: String,
    pub name: String,
    pub level: i32,
    pub breed_name: Option<Names>,
    pub head: Option<String>,
    pub sex: Option<CharacterSex>,
    /// When it was last seen in game, in milliseconds since 1970.
    pub last_seen: f64,
    pub place: Option<Place>,
    /// The id of the blueprint it runs, none until the player chooses one.
    pub blueprint: Option<String>,
    /// Its own values of its blueprint's settings as JSON, by variable, which the interface reads by their type; one
    /// left out takes the blueprint's default.
    pub settings: BTreeMap<String, String>,
    /// The settings whose values a new version of its blueprint could not keep, by variable, until the player closes
    /// their notice.
    pub dropped: Vec<String>,
}

/// Why a character was not forgotten.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ForgetError {
    NoSuchCharacter,
    NoFolder,
    /// The system could not move its file to the trash: its own words.
    NotForgotten {
        reason: String,
    },
}

impl Unfinished for ForgetError {
    fn unfinished(reason: String) -> Self {
        Self::NotForgotten { reason }
    }
}

/// Why the characters played were not listed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PlayedError {
    /// The list stopped before it ended: a bug, in the system's words.
    NotListed { reason: String },
}

impl Unfinished for PlayedError {
    fn unfinished(reason: String) -> Self {
        Self::NotListed { reason }
    }
}

/// The characters played and the files kept as they are.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct PlayedList {
    pub characters: Vec<PlayedCharacter>,
    /// The characters' files that do not read, kept untouched (ADR 0015); the view reports them with the Library's
    /// own, decided with the owner.
    pub kept: Vec<KeptFile>,
}

fn listed(files: &PlayersFiles, data: Option<&LoadedData>) -> PlayedList {
    let Some(store) = files.store() else {
        return PlayedList {
            characters: Vec::new(),
            kept: Vec::new(),
        };
    };
    let named = data.and_then(LoadedData::named);
    let played = store.played();
    let kept = played.kept.iter().map(|file| {
        tauri_plugin_log::log::warn!("{} is kept as it is: {}", file.path.display(), file.why);
        KeptFile {
            path: file.path.display().to_string(),
            why: (&file.why).into(),
        }
    });
    let kept = kept.collect();
    let characters = played.read.into_iter().map(|character| {
        let sex = match character.sex.as_deref() {
            Some("female") => Some(Sex::Female),
            Some("male") => Some(Sex::Male),
            _ => None,
        };
        let who = Who {
            id: character.id,
            name: character.name.clone(),
            level: character.level,
            breed: character.breed,
            sex,
        };
        let (breed_name, head) = breed(Some(&who), named);
        PlayedCharacter {
            key: character.key(),
            name: character.name,
            level: character.level,
            breed_name,
            head,
            sex: sex.map(CharacterSex::from),
            #[expect(clippy::cast_precision_loss, reason = "a date in milliseconds is far below 2^53")]
            last_seen: character.last_seen as f64,
            place: character
                .map_id
                .map(|map_id| place(map_id, named.map(|named| named.world))),
            blueprint: character.blueprint,
            settings: character
                .settings
                .into_iter()
                .map(|(variable, value)| (variable, value.to_string()))
                .collect(),
            dropped: character.dropped,
        }
    });
    PlayedList {
        characters: characters.collect(),
        kept,
    }
}

/// The characters played, the most recently seen first, and their files kept.
#[tauri::command]
#[specta::specta]
pub async fn played_characters(app: tauri::AppHandle) -> Result<PlayedList, PlayedError> {
    blocking(move || {
        let files = app.state::<PlayersFiles>();
        let data = app.try_state::<LoadedData>();
        Ok(listed(&files, data.as_deref()))
    })
    .await
}

/// Sends `path` to the system's trash (a character forgotten, a blueprint deleted), on a thread of its own so the trash's COM set-up on Windows meets no thread
/// that set it up otherwise. On macOS through the file manager, without asking to control the Finder, at the cost of
/// "Put Back" on some versions (the owner, 2026-11-14).
pub(super) fn to_trash(path: &std::path::Path) -> std::io::Result<()> {
    let path = path.to_path_buf();
    let deleted = std::thread::spawn(move || {
        #[cfg(target_os = "macos")]
        {
            use trash::macos::{DeleteMethod, TrashContextExtMacos};
            let mut context = trash::TrashContext::default();
            context.set_delete_method(DeleteMethod::NsFileManager);
            context.delete(&path)
        }
        #[cfg(not(target_os = "macos"))]
        trash::delete(&path)
    });
    match deleted.join() {
        Ok(deleted) => deleted.map_err(std::io::Error::other),
        Err(_) => Err(std::io::Error::other("the trash failed")),
    }
}

/// Forget: the file of the character `key` goes to the system's trash.
#[tauri::command]
#[specta::specta]
pub async fn forget_character(app: tauri::AppHandle, key: String) -> Result<(), ForgetError> {
    let handle = app.clone();
    let forgotten = blocking(move || {
        let files = app.state::<PlayersFiles>();
        let store = files.store().ok_or(ForgetError::NoFolder)?;
        match store.forget(&key, to_trash) {
            Ok(()) => Ok(()),
            Err(StorageError::NoSuchCharacter { .. }) => Err(ForgetError::NoSuchCharacter),
            Err(error) => Err(ForgetError::NotForgotten {
                reason: error.to_string(),
            }),
        }
    })
    .await;
    if forgotten.is_ok() {
        let _ = PlayedChanged.emit(&handle);
    }
    forgotten
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{View, Who};
    use crate::ipc::shared::Unloaded;
    use crate::storage::played::Remembering;
    use crate::storage::tests::Folder;
    use crate::storage::{CHARACTER_SCHEMA, Store};

    const KALYX: i64 = 0x9e_447f_0126;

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

    #[test]
    fn the_list_names_each_character_played_and_reports_the_files_kept() {
        let folder = Folder::new("ipc-played");
        let store = Store::new(folder.path().to_path_buf());
        let mut remembering = Remembering::default();
        let mut female = view(KALYX, "Kalyx", 54, Some(191_104_002));
        if let Some(who) = female.who.as_mut() {
            who.sex = Some(Sex::Female);
        }
        for character in remembering.seen(Some(&female), 1_000) {
            store.remember(&character).unwrap_or_else(|error| panic!("{error}"));
        }
        std::fs::write(folder.path().join("characters/1-2.json"), "{").unwrap_or_else(|error| panic!("{error}"));
        let list = listed(
            &PlayersFiles::new(Some(store)),
            Some(&LoadedData(Err(Unloaded::NoResources("no data".into())), None)),
        );
        let character = list.characters.first().unwrap_or_else(|| panic!("{list:?}"));
        assert_eq!(character.key, format!("294-{KALYX}"));
        assert_eq!(
            (character.sex, character.last_seen, character.breed_name.clone()),
            (Some(CharacterSex::Female), 1_000.0, None)
        );
        assert_eq!(character.place.as_ref().map(|place| place.map_id), Some(191_104_002.0));
        assert!(
            matches!(
                list.kept.as_slice(),
                [KeptFile {
                    why: crate::ipc::studio::blueprints::KeptWhy::NotACharacter { .. },
                    ..
                }]
            ),
            "{:?}",
            list.kept
        );
        assert_eq!(listed(&PlayersFiles::new(None), None).characters, []);
    }

    #[test]
    fn a_sex_written_by_hand_otherwise_is_no_sex() {
        let folder = Folder::new("ipc-played-sex");
        let store = Store::new(folder.path().to_path_buf());
        let character = Played {
            schema: CHARACTER_SCHEMA,
            id: KALYX,
            name: "Kalyx".into(),
            level: 1,
            breed: 8,
            sex: Some("Female".into()),
            last_seen: 1,
            map_id: None,
            blueprint: None,
            settings: BTreeMap::new(),
            blueprint_version: None,
            dropped: Vec::new(),
        };
        store.remember(&character).unwrap_or_else(|error| panic!("{error}"));
        let list = listed(&PlayersFiles::new(Some(store)), None);
        assert_eq!(list.characters.first().map(|it| it.sex), Some(None));
    }
}
