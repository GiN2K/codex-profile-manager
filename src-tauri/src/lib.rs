mod commands;
mod core;
mod errors;
mod models;

use commands::codex::{
    check_login_status, launch_codex_with_profile, login_profile, open_profile_folder,
};
use commands::profiles::{
    create_profile, delete_profile, list_profiles, set_default_profile, update_profile,
};
use commands::settings::{get_settings, update_settings};
use commands::usage::{refresh_all_usage, refresh_usage};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            list_profiles,
            create_profile,
            update_profile,
            delete_profile,
            check_login_status,
            login_profile,
            refresh_usage,
            refresh_all_usage,
            set_default_profile,
            launch_codex_with_profile,
            open_profile_folder,
            get_settings,
            update_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running Codex Profile Manager");
}
