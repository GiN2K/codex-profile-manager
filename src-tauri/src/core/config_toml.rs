use std::fs;
use std::path::Path;

use toml_edit::{value, DocumentMut};

use crate::errors::AppResult;

pub fn ensure_file_auth_config(codex_home: &Path) -> AppResult<()> {
    fs::create_dir_all(codex_home)?;
    let config_path = codex_home.join("config.toml");
    let existing = if config_path.exists() {
        fs::read_to_string(&config_path)?
    } else {
        String::new()
    };

    let mut doc = existing
        .parse::<DocumentMut>()
        .unwrap_or_else(|_| DocumentMut::new());
    doc["cli_auth_credentials_store"] = value("file");
    fs::write(config_path, doc.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::ensure_file_auth_config;

    #[test]
    fn creates_config_with_file_auth() {
        let dir = tempdir().unwrap();
        ensure_file_auth_config(dir.path()).unwrap();
        let config = fs::read_to_string(dir.path().join("config.toml")).unwrap();
        assert!(config.contains("cli_auth_credentials_store = \"file\""));
    }

    #[test]
    fn preserves_existing_config_values() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("config.toml"), "model = \"gpt-5.4\"\n").unwrap();
        ensure_file_auth_config(dir.path()).unwrap();
        let config = fs::read_to_string(dir.path().join("config.toml")).unwrap();
        assert!(config.contains("model = \"gpt-5.4\""));
        assert!(config.contains("cli_auth_credentials_store = \"file\""));
    }
}
