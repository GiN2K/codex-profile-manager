use std::fs;
use std::path::Path;

use chrono::{TimeZone, Utc};
use reqwest::StatusCode;
use serde_json::Value;
use tauri::AppHandle;

use crate::core::redaction::redact_secrets;
use crate::core::storage::{get_profile, load_profiles, load_settings, replace_profile};
use crate::errors::{AppError, AppResult};
use crate::models::{
    CreditsSnapshot, Profile, UsageEndpointMode, UsageSnapshot, UsageSource, UsageWindow,
};

const API_CODEX_USAGE_URL: &str = "https://chatgpt.com/api/codex/usage";
const BACKEND_WHAM_USAGE_URL: &str = "https://chatgpt.com/backend-api/wham/usage";
const BEST_EFFORT_WARNING: &str =
    "Best effort: Codex usage uses an internal endpoint that may change.";

#[tauri::command]
pub async fn refresh_usage(app: AppHandle, id: String) -> AppResult<UsageSnapshot> {
    let settings = load_settings(&app)?;
    let mut profile = get_profile(&app, &id)?;
    let snapshot = fetch_usage_for_profile(
        Path::new(&profile.codex_home_path),
        &settings.usage_endpoint_mode,
        settings.show_raw_json,
    )
    .await?;
    profile.last_usage = Some(snapshot.clone());
    profile.last_usage_fetch_at = Some(Utc::now().to_rfc3339());
    profile.last_error = snapshot.warning.clone();
    profile.updated_at = Utc::now().to_rfc3339();
    replace_profile(&app, profile)?;
    Ok(snapshot)
}

#[tauri::command]
pub async fn refresh_all_usage(app: AppHandle) -> AppResult<Vec<Profile>> {
    let profiles = load_profiles(&app)?;
    for chunk in profiles.chunks(2) {
        let futures = chunk
            .iter()
            .map(|profile| fetch_and_store_profile_usage(app.clone(), profile.id.clone()));
        futures::future::join_all(futures).await;
    }
    load_profiles(&app)
}

async fn fetch_and_store_profile_usage(app: AppHandle, id: String) {
    let _ = refresh_usage(app, id).await;
}

pub async fn fetch_usage_for_profile(
    codex_home: &Path,
    mode: &UsageEndpointMode,
    show_raw_json: bool,
) -> AppResult<UsageSnapshot> {
    let auth_path = codex_home.join("auth.json");
    if !auth_path.exists() {
        return Err(AppError::new(
            "auth_missing",
            "Could not find access token in this profile. Try logging in again.",
        ));
    }
    let auth_value: Value = serde_json::from_str(&fs::read_to_string(auth_path)?)?;
    let token = extract_access_token(&auth_value).ok_or_else(|| {
        AppError::new(
            "token_missing",
            "Could not find access token in this profile. Try logging in again.",
        )
    })?;

    let urls = match mode {
        UsageEndpointMode::Auto => vec![API_CODEX_USAGE_URL, BACKEND_WHAM_USAGE_URL],
        UsageEndpointMode::ApiCodexUsage => vec![API_CODEX_USAGE_URL],
        UsageEndpointMode::BackendWhamUsage => vec![BACKEND_WHAM_USAGE_URL],
    };

    let client = reqwest::Client::builder()
        .user_agent("codex-profile-manager/0.1 best-effort")
        .build()?;
    let mut last_error = None;
    for url in urls {
        match fetch_usage_url(&client, url, &token, show_raw_json).await {
            Ok(snapshot) => return Ok(snapshot),
            Err(err) => last_error = Some(err),
        }
    }
    Err(last_error.unwrap_or_else(|| {
        AppError::new(
            "usage_unavailable",
            "Usage data is unavailable for this profile.",
        )
    }))
}

async fn fetch_usage_url(
    client: &reqwest::Client,
    url: &str,
    token: &str,
    show_raw_json: bool,
) -> AppResult<UsageSnapshot> {
    let response = client.get(url).bearer_auth(token).send().await?;
    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
        return Err(AppError::new(
            "usage_unauthorized",
            "Session expired or unauthorized. Re-login this profile.",
        ));
    }
    if status == StatusCode::TOO_MANY_REQUESTS {
        return Err(AppError::new(
            "usage_rate_limited",
            "Usage endpoint is rate-limited. Please try again later.",
        ));
    }
    if !status.is_success() {
        return Err(AppError::with_details(
            "usage_http_error",
            "Usage endpoint returned an error.",
            format!("{} {}", status, redact_secrets(&body)),
        ));
    }
    let value: Value = serde_json::from_str(&body).map_err(|err| {
        AppError::with_details(
            "usage_shape_changed",
            "Usage endpoint response shape changed. Raw response available in debug mode.",
            err.to_string(),
        )
    })?;
    normalize_usage_response(value, show_raw_json)
}

pub fn extract_access_token(value: &Value) -> Option<String> {
    let mut found = Vec::new();
    collect_token_candidates(value, None, &mut found);
    found
        .into_iter()
        .find(|(_, candidate)| looks_like_access_token(candidate))
        .map(|(_, candidate)| candidate)
}

fn collect_token_candidates(value: &Value, key: Option<&str>, found: &mut Vec<(String, String)>) {
    match value {
        Value::Object(map) => {
            for (child_key, child_value) in map {
                collect_token_candidates(child_value, Some(child_key), found);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_token_candidates(item, key, found);
            }
        }
        Value::String(text) => {
            let key_name = key.unwrap_or_default().to_ascii_lowercase();
            if key_name.contains("access") && key_name.contains("token") {
                found.push((key_name, text.clone()));
            }
        }
        _ => {}
    }
}

fn looks_like_access_token(value: &str) -> bool {
    value.len() > 20 && !value.to_ascii_lowercase().contains("refresh")
}

pub fn normalize_usage_response(value: Value, show_raw_json: bool) -> AppResult<UsageSnapshot> {
    let preferred = select_codex_snapshot(&value).unwrap_or(&value);
    let rate_limit = preferred
        .get("rate_limit")
        .or_else(|| preferred.get("rateLimit"))
        .unwrap_or(preferred);
    let primary = rate_limit
        .get("primary_window")
        .or_else(|| rate_limit.get("primaryWindow"))
        .or_else(|| preferred.get("primary"));
    let secondary = rate_limit
        .get("secondary_window")
        .or_else(|| rate_limit.get("secondaryWindow"))
        .or_else(|| preferred.get("secondary"));

    let snapshot = UsageSnapshot {
        plan_type: preferred
            .get("plan_type")
            .or_else(|| preferred.get("planType"))
            .and_then(Value::as_str)
            .map(ToString::to_string),
        primary_window: primary.and_then(|v| normalize_window(v, "5h")),
        secondary_window: secondary.and_then(|v| normalize_window(v, "weekly")),
        credits: preferred
            .get("credits")
            .and_then(|credits| normalize_credits(credits)),
        code_review_rate_limit: preferred
            .get("code_review_rate_limit")
            .or_else(|| preferred.get("codeReviewRateLimit"))
            .cloned(),
        raw: show_raw_json.then_some(value),
        source: UsageSource::CodexInternalUsageEndpoint,
        warning: Some(BEST_EFFORT_WARNING.to_string()),
    };

    if snapshot.primary_window.is_none()
        && snapshot.secondary_window.is_none()
        && snapshot.credits.is_none()
        && snapshot.plan_type.is_none()
    {
        return Err(AppError::new(
            "usage_shape_changed",
            "Usage endpoint response shape changed. Raw response available in debug mode.",
        ));
    }
    Ok(snapshot)
}

fn select_codex_snapshot(value: &Value) -> Option<&Value> {
    if let Some(items) = value.as_array() {
        return items
            .iter()
            .find(|item| {
                item.get("limit_id")
                    .or_else(|| item.get("limitId"))
                    .and_then(Value::as_str)
                    == Some("codex")
            })
            .or_else(|| items.first());
    }
    if let Some(items) = value.get("rate_limits").and_then(Value::as_array) {
        return items
            .iter()
            .find(|item| {
                item.get("limit_id")
                    .or_else(|| item.get("limitId"))
                    .and_then(Value::as_str)
                    == Some("codex")
            })
            .or_else(|| items.first());
    }
    if let Some(items) = value.get("rateLimits").and_then(Value::as_array) {
        return items.first();
    }
    None
}

fn normalize_window(value: &Value, fallback_label: &str) -> Option<UsageWindow> {
    let used = number(value, &["used_percent", "usedPercent"]);
    let seconds = int(value, &["limit_window_seconds", "limitWindowSeconds"])
        .or_else(|| int(value, &["window_seconds", "windowSeconds"]))
        .or_else(|| int(value, &["window_minutes", "windowMinutes"]).map(|minutes| minutes * 60));
    let reset_at = int(value, &["reset_at", "resetAt", "resets_at", "resetsAt"]);
    Some(UsageWindow {
        used_percent: used.map(clamp_percent),
        remaining_percent: used.map(|percent| clamp_percent(100.0 - percent)),
        limit_window_seconds: seconds,
        reset_at,
        reset_at_iso: reset_at.and_then(reset_at_iso),
        label: window_label(seconds, fallback_label),
    })
}

fn normalize_credits(value: &Value) -> Option<CreditsSnapshot> {
    Some(CreditsSnapshot {
        has_credits: bool_value(value, &["has_credits", "hasCredits"]),
        unlimited: bool_value(value, &["unlimited"]),
        balance: value.get("balance").and_then(|balance| {
            balance
                .as_str()
                .map(ToString::to_string)
                .or_else(|| balance.as_f64().map(|number| number.to_string()))
        }),
    })
}

fn number(value: &Value, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|key| value.get(*key)?.as_f64())
}

fn int(value: &Value, keys: &[&str]) -> Option<i64> {
    keys.iter().find_map(|key| value.get(*key)?.as_i64())
}

fn bool_value(value: &Value, keys: &[&str]) -> Option<bool> {
    keys.iter().find_map(|key| value.get(*key)?.as_bool())
}

pub fn clamp_percent(value: f64) -> f64 {
    value.clamp(0.0, 100.0)
}

fn reset_at_iso(timestamp: i64) -> Option<String> {
    Utc.timestamp_opt(timestamp, 0)
        .single()
        .map(|date| date.to_rfc3339())
}

fn window_label(seconds: Option<i64>, fallback: &str) -> String {
    match seconds {
        Some(value) if (value - 18_000).abs() <= 300 => "5h".to_string(),
        Some(value) if (value - 604_800).abs() <= 3_600 => "weekly".to_string(),
        Some(value) if value >= 86_400 => format!("{}d", value / 86_400),
        Some(value) if value >= 3_600 => format!("{}h", value / 3_600),
        Some(value) if value >= 60 => format!("{}m", value / 60),
        Some(value) => format!("{}s", value),
        None => fallback.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{clamp_percent, extract_access_token, normalize_usage_response};

    #[test]
    fn extracts_nested_access_token() {
        let value = json!({
            "auth_mode": "chatgpt",
            "tokens": {
                "access_token": "eyJabcdefghijklmnopqrstuvwxyz.abcdefghijklmnopqrstuvwxyz.sig",
                "refresh_token": "refresh"
            }
        });
        assert!(extract_access_token(&value).unwrap().starts_with("eyJ"));
    }

    #[test]
    fn parses_example_usage_response() {
        let value = json!({
            "plan_type": "plus",
            "rate_limit": {
                "primary_window": {
                    "used_percent": 42,
                    "limit_window_seconds": 18000,
                    "reset_at": 1770000000
                },
                "secondary_window": {
                    "used_percent": 84,
                    "limit_window_seconds": 604800,
                    "reset_at": 1770500000
                }
            },
            "credits": {
                "has_credits": true,
                "unlimited": false,
                "balance": "9.99"
            }
        });
        let snapshot = normalize_usage_response(value, false).unwrap();
        assert_eq!(snapshot.plan_type.as_deref(), Some("plus"));
        assert_eq!(
            snapshot.primary_window.unwrap().remaining_percent,
            Some(58.0)
        );
        assert_eq!(snapshot.secondary_window.unwrap().label, "weekly");
        assert_eq!(snapshot.credits.unwrap().balance.as_deref(), Some("9.99"));
    }

    #[test]
    fn clamps_remaining_percent() {
        assert_eq!(clamp_percent(-5.0), 0.0);
        assert_eq!(clamp_percent(105.0), 100.0);
    }

    #[test]
    fn converts_reset_timestamp_to_iso() {
        let value = json!({
            "plan_type": "plus",
            "rate_limit": {
                "primary_window": {
                    "used_percent": 1,
                    "limit_window_seconds": 18000,
                    "reset_at": 1770000000
                }
            }
        });
        let snapshot = normalize_usage_response(value, false).unwrap();
        assert!(snapshot
            .primary_window
            .unwrap()
            .reset_at_iso
            .unwrap()
            .starts_with("2026-02-"));
    }
}
