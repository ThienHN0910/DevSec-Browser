use once_cell::sync::Lazy;
use regex::Regex;

static SAFE_TOKEN_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[a-zA-Z0-9_-]{1,32}$").expect("valid regex"));

pub fn is_safe_token(value: &str) -> bool {
    SAFE_TOKEN_RE.is_match(value)
}

#[cfg(test)]
mod tests {
    use super::is_safe_token;

    #[test]
    fn accepts_safe_tokens() {
        assert!(is_safe_token("pm2"));
        assert!(is_safe_token("nginx_reload-01"));
    }

    #[test]
    fn rejects_unsafe_tokens() {
        assert!(!is_safe_token("pm2; rm -rf /"));
        assert!(!is_safe_token("../../etc/passwd"));
    }
}
