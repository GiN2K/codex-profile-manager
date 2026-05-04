use tauri::AppHandle;

use crate::core::storage::{load_settings, save_settings};
use crate::errors::AppResult;
use crate::models::{Settings, SettingsInput};

#[tauri::command]
pub fn get_settings(app: AppHandle) -> AppResult<Settings> {
    load_settings(&app)
}

#[tauri::command]
pub fn update_settings(app: AppHandle, input: SettingsInput) -> AppResult<Settings> {
    let mut settings = load_settings(&app)?;
    if let Some(path) = input.codex_binary_path {
        let trimmed = path.trim();
        settings.codex_binary_path = if trimmed.is_empty() {
            "codex".to_string()
        } else {
            trimmed.to_string()
        };
    }
    if let Some(mode) = input.usage_endpoint_mode {
        settings.usage_endpoint_mode = mode;
    }
    if let Some(mode) = input.default_launch_mode {
        settings.default_launch_mode = mode;
    }
    if let Some(show_raw_json) = input.show_raw_json {
        settings.show_raw_json = show_raw_json;
    }
    if let Some(sync) = input.sync_selected_profile_to_default_codex_home {
        settings.sync_selected_profile_to_default_codex_home = sync;
    }
    save_settings(&app, &settings)?;
    Ok(settings)
}
