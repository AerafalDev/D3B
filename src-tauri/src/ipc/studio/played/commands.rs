//! The commands that change a character's blueprint and settings (`docs/bot.md`, "The concepts"; ADR 0014), and the
//! update at start that brings the characters to the new versions of D3B's blueprints; the rules are
//! `storage::played`'s.

use serde::Serialize;
use specta::Type;
use tauri::Manager;
use tauri_specta::Event;

use super::PlayedChanged;
use crate::bot;
use crate::ipc::shared::{PlayersFiles, Unfinished, blocking};
use crate::storage::Store;
use crate::storage::played::{self, NotCarried};

/// Why a character's blueprint or setting was not changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SettingError {
    NoSuchCharacter,
    NoFolder,
    NoSuchBlueprint,
    /// The character's blueprint sets no such variable per character, or it runs none.
    NoSuchSetting,
    /// Not a value of the setting's type, or out of its bounds.
    Refused,
    /// The system could not read or write its file: its own words.
    NotSaved {
        reason: String,
    },
}

impl Unfinished for SettingError {
    fn unfinished(reason: String) -> Self {
        Self::NotSaved { reason }
    }
}

impl From<played::SettingError> for SettingError {
    fn from(error: played::SettingError) -> Self {
        match error {
            played::SettingError::NoSuchCharacter => Self::NoSuchCharacter,
            played::SettingError::NoSuchBlueprint => Self::NoSuchBlueprint,
            played::SettingError::NoSuchSetting => Self::NoSuchSetting,
            played::SettingError::Refused => Self::Refused,
            played::SettingError::NotSaved { reason } => Self::NotSaved { reason },
        }
    }
}

/// Runs `change` on the player's folder away from the webview's thread, and says the characters changed when it did.
async fn changed(
    app: tauri::AppHandle,
    change: impl FnOnce(&Store) -> Result<(), played::SettingError> + Send + 'static,
) -> Result<(), SettingError> {
    let handle = app.clone();
    let done = blocking(move || {
        let files = app.state::<PlayersFiles>();
        Ok(change(files.store().ok_or(SettingError::NoFolder)?)?)
    })
    .await;
    if done.is_ok() {
        let _ = PlayedChanged.emit(&handle);
    }
    done
}

/// The character `key` runs the blueprint `blueprint`, or none.
#[tauri::command]
#[specta::specta]
pub async fn set_character_blueprint(
    app: tauri::AppHandle,
    key: String,
    blueprint: Option<String>,
) -> Result<(), SettingError> {
    changed(app, move |store| played::choose(store, &key, blueprint.as_deref())).await
}

/// The character `key`'s own value of its setting `variable`, as JSON; none resets it to the blueprint's default.
#[tauri::command]
#[specta::specta]
pub async fn set_character_setting(
    app: tauri::AppHandle,
    key: String,
    variable: String,
    value: Option<String>,
) -> Result<(), SettingError> {
    changed(app, move |store| played::set(store, &key, &variable, value.as_deref())).await
}

/// Closes the notice of the settings a new version of the character `key`'s blueprint could not keep.
#[tauri::command]
#[specta::specta]
pub async fn dismiss_dropped_settings(app: tauri::AppHandle, key: String) -> Result<(), SettingError> {
    changed(app, move |store| played::dismiss(store, &key)).await
}

/// At start, brings the characters to the versions of D3B's blueprints this version ships, away from the webview.
pub fn update_at_start(app: &tauri::AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let given = match bot::given() {
            Ok(given) => given,
            Err(error) => {
                tauri_plugin_log::log::error!("D3B's blueprints do not read, no character is updated: {error}");
                return;
            }
        };
        let files = app.state::<PlayersFiles>();
        let Some(store) = files.store() else { return };
        let (updated, failed) = played::update(store, &given);
        for NotCarried { name, error } in failed {
            tauri_plugin_log::log::warn!("{name} is not brought to its blueprint's new version: {error}");
        }
        if updated > 0 {
            let _ = PlayedChanged.emit(&app);
        }
    });
}
