use chrono::Utc;
use std::path::Path;
use tauri::AppHandle;

use crate::core::process::{
    launch_codex_terminal, launch_login_terminal, open_folder, run_codex_capture,
};
use crate::core::storage::{get_profile, load_settings, replace_profile};
use crate::errors::AppResult;
use crate::models::{CommandResult, LoginMode, LoginStatus};

#[tauri::command]
pub async fn check_login_status(app: AppHandle, id: String) -> AppResult<LoginStatus> {
    let settings = load_settings(&app)?;
    let mut profile = get_profile(&app, &id)?;
    let (success, output) = run_codex_capture(
        &settings.codex_binary_path,
        Path::new(&profile.codex_home_path),
        &["login", "status"],
        15,
    )
    .await?;
    let status = if success {
        LoginStatus::LoggedIn
    } else if output.to_lowercase().contains("not") || output.to_lowercase().contains("login") {
        LoginStatus::NotLoggedIn
    } else {
        LoginStatus::Unknown
    };
    profile.last_login_status = Some(status.clone());
    profile.last_error = (!success).then_some(output);
    profile.updated_at = Utc::now().to_rfc3339();
    replace_profile(&app, profile)?;
    Ok(status)
}

#[tauri::command]
pub fn login_profile(app: AppHandle, id: String, mode: LoginMode) -> AppResult<CommandResult> {
    let settings = load_settings(&app)?;
    let profile = get_profile(&app, &id)?;
    launch_login_terminal(
        &settings.codex_binary_path,
        Path::new(&profile.codex_home_path),
        matches!(mode, LoginMode::DeviceAuth),
        &profile.display_name,
    )
}

#[tauri::command]
pub fn launch_codex_with_profile(app: AppHandle, id: String) -> AppResult<CommandResult> {
    let settings = load_settings(&app)?;
    let profile = get_profile(&app, &id)?;
    launch_codex_terminal(
        &settings.codex_binary_path,
        Path::new(&profile.codex_home_path),
        &profile.display_name,
    )
}

#[tauri::command]
pub fn open_profile_folder(app: AppHandle, id: String) -> AppResult<CommandResult> {
    let profile = get_profile(&app, &id)?;
    open_folder(Path::new(&profile.codex_home_path))
}
