use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use tokio::process::Command as TokioCommand;
use tokio::time::timeout;

use crate::core::redaction::redact_secrets;
use crate::errors::{AppError, AppResult};
use crate::models::CommandResult;

pub async fn run_codex_capture(
    codex_binary: &str,
    codex_home: &Path,
    args: &[&str],
    timeout_secs: u64,
) -> AppResult<(bool, String)> {
    let mut command = TokioCommand::new(codex_binary);
    command.args(args);
    command.env("CODEX_HOME", codex_home);
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());

    let output = timeout(Duration::from_secs(timeout_secs), command.output())
        .await
        .map_err(|_| AppError::new("process_timeout", "Codex command timed out."))??;
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok((output.status.success(), redact_secrets(&combined)))
}

pub fn launch_login_terminal(
    codex_binary: &str,
    codex_home: &Path,
    device_auth: bool,
    profile_name: &str,
) -> AppResult<CommandResult> {
    let args = if device_auth {
        "login --device-auth"
    } else {
        "login"
    };
    let command_text = shell_command_text(codex_binary, codex_home, args);
    spawn_external_terminal(&command_text)?;
    Ok(CommandResult {
        success: true,
        message: format!(
            "Opened an external terminal for Codex login using profile \"{}\".",
            profile_name
        ),
        command: Some(command_text),
        details: Some("After login completes, return here and use Check status.".to_string()),
    })
}

pub fn launch_codex_terminal(
    codex_binary: &str,
    codex_home: &Path,
    profile_name: &str,
) -> AppResult<CommandResult> {
    let command_text = shell_command_text(codex_binary, codex_home, "");
    spawn_external_terminal(&command_text)?;
    Ok(CommandResult {
        success: true,
        message: format!("Launched Codex with profile \"{}\".", profile_name),
        command: Some(command_text),
        details: None,
    })
}

pub fn open_folder(path: &Path) -> AppResult<CommandResult> {
    open::that(path).map_err(|err| {
        AppError::with_details(
            "open_folder_failed",
            "Could not open the profile folder.",
            err.to_string(),
        )
    })?;
    Ok(CommandResult {
        success: true,
        message: "Opened profile folder.".to_string(),
        command: None,
        details: Some(path.to_string_lossy().to_string()),
    })
}

pub fn shell_command_text(codex_binary: &str, codex_home: &Path, args: &str) -> String {
    let home = codex_home.to_string_lossy();
    if cfg!(windows) {
        let binary = powershell_executable(codex_binary);
        let suffix = if args.trim().is_empty() {
            String::new()
        } else {
            format!(" {}", args)
        };
        format!("$env:CODEX_HOME=\"{}\"; {}{}", home, binary, suffix)
    } else {
        let binary = sh_executable(codex_binary);
        let suffix = if args.trim().is_empty() {
            String::new()
        } else {
            format!(" {}", args)
        };
        format!("CODEX_HOME=\"{}\" {}{}", home, binary, suffix)
    }
}

fn powershell_executable(value: &str) -> String {
    if value.contains(' ') || value.contains('\\') || value.contains('/') {
        format!("& \"{}\"", value.replace('"', "`\""))
    } else {
        value.to_string()
    }
}

fn sh_executable(value: &str) -> String {
    if value.contains(' ') || value.contains('/') || value.contains('\\') {
        format!("\"{}\"", value.replace('"', "\\\""))
    } else {
        value.to_string()
    }
}

fn spawn_external_terminal(command_text: &str) -> AppResult<()> {
    #[cfg(target_os = "windows")]
    {
        let wt = Command::new("wt")
            .args(["powershell", "-NoExit", "-Command", command_text])
            .spawn();
        if wt.is_ok() {
            return Ok(());
        }
        let argument_list = format!("-NoExit -Command {}", quote_powershell(command_text));
        Command::new("powershell")
            .arg("-NoProfile")
            .arg("-Command")
            .arg("Start-Process")
            .arg("powershell")
            .arg("-ArgumentList")
            .arg(argument_list)
            .spawn()
            .map_err(|err| {
                AppError::with_details(
                    "terminal_launch_failed",
                    "Could not open an external terminal. Use the copyable command instead.",
                    err.to_string(),
                )
            })?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "tell application \"Terminal\" to do script {}",
            quote_osascript(command_text)
        );
        Command::new("osascript")
            .args(["-e", &script])
            .spawn()
            .map_err(|err| {
                AppError::with_details(
                    "terminal_launch_failed",
                    "Could not open Terminal. Use the copyable command instead.",
                    err.to_string(),
                )
            })?;
        Ok(())
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("sh")
            .args(["-lc", command_text])
            .spawn()
            .map_err(|err| {
                AppError::with_details(
                    "terminal_launch_failed",
                    "Could not launch Codex. Use the copyable command instead.",
                    err.to_string(),
                )
            })?;
        Ok(())
    }
}

#[cfg(target_os = "windows")]
fn quote_powershell(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

#[cfg(target_os = "macos")]
fn quote_osascript(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}
