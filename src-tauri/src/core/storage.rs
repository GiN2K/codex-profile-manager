use std::fs;
use std::path::PathBuf;

use chrono::Utc;
use tauri::{AppHandle, Manager};
use uuid::Uuid;

use crate::core::config_toml::ensure_file_auth_config;
use crate::errors::{AppError, AppResult};
use crate::models::{Profile, ProfileInput, Settings};

pub fn app_data_dir(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|err| {
        AppError::with_details(
            "path_error",
            "Could not resolve app data directory.",
            err.to_string(),
        )
    })?;
    fs::create_dir_all(dir.join("profiles"))?;
    Ok(dir)
}

fn profiles_path(app: &AppHandle) -> AppResult<PathBuf> {
    Ok(app_data_dir(app)?.join("profiles.json"))
}

fn settings_path(app: &AppHandle) -> AppResult<PathBuf> {
    Ok(app_data_dir(app)?.join("settings.json"))
}

pub fn load_profiles(app: &AppHandle) -> AppResult<Vec<Profile>> {
    let path = profiles_path(app)?;
    if !path.exists() {
        save_profiles(app, &[])?;
        return Ok(Vec::new());
    }
    let data = fs::read_to_string(path)?;
    if data.trim().is_empty() {
        return Ok(Vec::new());
    }
    Ok(serde_json::from_str(&data)?)
}

pub fn save_profiles(app: &AppHandle, profiles: &[Profile]) -> AppResult<()> {
    let path = profiles_path(app)?;
    fs::write(path, serde_json::to_string_pretty(profiles)?)?;
    Ok(())
}

pub fn load_settings(app: &AppHandle) -> AppResult<Settings> {
    let path = settings_path(app)?;
    if !path.exists() {
        let settings = Settings::default();
        save_settings(app, &settings)?;
        return Ok(settings);
    }
    let data = fs::read_to_string(path)?;
    if data.trim().is_empty() {
        return Ok(Settings::default());
    }
    Ok(serde_json::from_str(&data)?)
}

pub fn save_settings(app: &AppHandle, settings: &Settings) -> AppResult<()> {
    let path = settings_path(app)?;
    fs::write(path, serde_json::to_string_pretty(settings)?)?;
    Ok(())
}

pub fn profile_codex_home(app: &AppHandle, id: &str) -> AppResult<PathBuf> {
    Ok(app_data_dir(app)?
        .join("profiles")
        .join(id)
        .join("codex-home"))
}

pub fn get_profile(app: &AppHandle, id: &str) -> AppResult<Profile> {
    load_profiles(app)?
        .into_iter()
        .find(|profile| profile.id == id)
        .ok_or_else(|| AppError::new("profile_not_found", "Profile not found."))
}

pub fn create_profile_record(app: &AppHandle, input: ProfileInput) -> AppResult<Profile> {
    let mut profiles = load_profiles(app)?;
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let codex_home = profile_codex_home(app, &id)?;
    ensure_file_auth_config(&codex_home)?;

    let profile = Profile {
        id,
        display_name: clean_string(input.display_name).unwrap_or_else(|| "New profile".to_string()),
        codex_home_path: codex_home.to_string_lossy().to_string(),
        created_at: now.clone(),
        updated_at: now,
        manual_plan_label: clean_string_opt(input.manual_plan_label),
        manual_renewal_date: clean_string_opt(input.manual_renewal_date),
        notes: clean_string_opt(input.notes),
        is_active_default: profiles.is_empty(),
        last_login_status: None,
        last_usage_fetch_at: None,
        last_usage: None,
        last_error: None,
    };
    profiles.push(profile.clone());
    save_profiles(app, &profiles)?;
    Ok(profile)
}

pub fn update_profile_record(app: &AppHandle, id: &str, input: ProfileInput) -> AppResult<Profile> {
    let mut profiles = load_profiles(app)?;
    let idx = profiles
        .iter()
        .position(|profile| profile.id == id)
        .ok_or_else(|| AppError::new("profile_not_found", "Profile not found."))?;
    profiles[idx].display_name =
        clean_string(input.display_name).unwrap_or_else(|| profiles[idx].display_name.clone());
    profiles[idx].manual_plan_label = clean_string_opt(input.manual_plan_label);
    profiles[idx].manual_renewal_date = clean_string_opt(input.manual_renewal_date);
    profiles[idx].notes = clean_string_opt(input.notes);
    profiles[idx].updated_at = Utc::now().to_rfc3339();
    let updated = profiles[idx].clone();
    save_profiles(app, &profiles)?;
    Ok(updated)
}

pub fn replace_profile(app: &AppHandle, profile: Profile) -> AppResult<Profile> {
    let mut profiles = load_profiles(app)?;
    let idx = profiles
        .iter()
        .position(|candidate| candidate.id == profile.id)
        .ok_or_else(|| AppError::new("profile_not_found", "Profile not found."))?;
    profiles[idx] = profile.clone();
    save_profiles(app, &profiles)?;
    Ok(profile)
}

pub fn delete_profile_record(app: &AppHandle, id: &str) -> AppResult<()> {
    let mut profiles = load_profiles(app)?;
    let before = profiles.len();
    profiles.retain(|profile| profile.id != id);
    if profiles.len() == before {
        return Err(AppError::new("profile_not_found", "Profile not found."));
    }
    if !profiles.iter().any(|profile| profile.is_active_default) {
        if let Some(first) = profiles.first_mut() {
            first.is_active_default = true;
            first.updated_at = Utc::now().to_rfc3339();
        }
    }
    save_profiles(app, &profiles)?;
    let profile_dir = app_data_dir(app)?.join("profiles").join(id);
    if profile_dir.exists() {
        fs::remove_dir_all(profile_dir)?;
    }
    Ok(())
}

pub fn set_default_profile_record(app: &AppHandle, id: &str) -> AppResult<Profile> {
    let mut profiles = load_profiles(app)?;
    if !profiles.iter().any(|profile| profile.id == id) {
        return Err(AppError::new("profile_not_found", "Profile not found."));
    }
    let now = Utc::now().to_rfc3339();
    let mut selected = None;
    for profile in &mut profiles {
        profile.is_active_default = profile.id == id;
        if profile.is_active_default {
            profile.updated_at = now.clone();
            selected = Some(profile.clone());
        }
    }
    save_profiles(app, &profiles)?;
    selected.ok_or_else(|| AppError::new("profile_not_found", "Profile not found."))
}

fn clean_string(value: String) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn clean_string_opt(value: Option<String>) -> Option<String> {
    value.and_then(clean_string)
}

#[cfg(test)]
mod tests {
    use std::fs;

    #[test]
    fn profile_json_round_trips() {
        let profile = crate::models::Profile {
            id: "id".to_string(),
            display_name: "Work".to_string(),
            codex_home_path: "/tmp/codex".to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            manual_plan_label: Some("Plus".to_string()),
            manual_renewal_date: None,
            notes: None,
            is_active_default: true,
            last_login_status: Some(crate::models::LoginStatus::LoggedIn),
            last_usage_fetch_at: None,
            last_usage: None,
            last_error: None,
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("profiles.json");
        fs::write(
            &path,
            serde_json::to_string_pretty(&vec![profile.clone()]).unwrap(),
        )
        .unwrap();
        let loaded: Vec<crate::models::Profile> =
            serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(loaded[0].id, profile.id);
        assert_eq!(loaded[0].last_login_status, profile.last_login_status);
    }
}
