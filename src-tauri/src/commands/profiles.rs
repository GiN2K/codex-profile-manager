use tauri::AppHandle;

use crate::core::storage::{
    create_profile_record, delete_profile_record, load_profiles, set_default_profile_record,
    update_profile_record,
};
use crate::errors::AppResult;
use crate::models::{CommandResult, Profile, ProfileInput};

#[tauri::command]
pub fn list_profiles(app: AppHandle) -> AppResult<Vec<Profile>> {
    load_profiles(&app)
}

#[tauri::command]
pub fn create_profile(app: AppHandle, input: ProfileInput) -> AppResult<Profile> {
    create_profile_record(&app, input)
}

#[tauri::command]
pub fn update_profile(app: AppHandle, id: String, input: ProfileInput) -> AppResult<Profile> {
    update_profile_record(&app, &id, input)
}

#[tauri::command]
pub fn delete_profile(app: AppHandle, id: String) -> AppResult<CommandResult> {
    delete_profile_record(&app, &id)?;
    Ok(CommandResult {
        success: true,
        message: "Profile deleted, including its local codex-home and cached credentials."
            .to_string(),
        command: None,
        details: None,
    })
}

#[tauri::command]
pub fn set_default_profile(app: AppHandle, id: String) -> AppResult<Profile> {
    set_default_profile_record(&app, &id)
}
