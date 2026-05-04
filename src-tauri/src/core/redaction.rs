use regex::Regex;

pub fn redact_secrets(input: &str) -> String {
    let patterns = [
        r#"(?i)(bearer\s+)[a-z0-9._-]{20,}"#,
        r#"(?i)(access_token['"\s:=]+)[a-z0-9._-]{20,}"#,
        r#"(?i)(refresh_token['"\s:=]+)[a-z0-9._-]{20,}"#,
        r#"(?i)(id_token['"\s:=]+)[a-z0-9._-]{20,}"#,
        r#"()(sk-[a-zA-Z0-9_-]{20,})"#,
        r#"()(eyJ[a-zA-Z0-9_-]+\.[a-zA-Z0-9_-]+\.[a-zA-Z0-9_-]+)"#,
    ];

    patterns.iter().fold(input.to_string(), |acc, pattern| {
        match Regex::new(pattern) {
            Ok(re) => re.replace_all(&acc, "$1[REDACTED]").to_string(),
            Err(_) => acc,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::redact_secrets;

    #[test]
    fn redacts_bearer_tokens_and_keys() {
        let input = "Authorization: Bearer eyJabc.def.ghi and sk-abcdefghijklmnopqrstuvwxyz";
        let redacted = redact_secrets(input);
        assert!(redacted.contains("[REDACTED]"));
        assert!(!redacted.contains("abcdefghijklmnopqrstuvwxyz"));
    }
}
