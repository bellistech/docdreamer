//! Link-scheme allow-list — BlackMage DD-2026-004.
//!
//! Markdown can carry links with arbitrary schemes. Only `http`, `https`, and
//! `mailto` may be handed to the operating system's URL opener; everything else
//! — `javascript:`, `file:`, `data:`, `vbscript:`, schemeless/relative — is
//! treated as inert. **Fails closed**: anything we cannot positively classify as
//! an allowed scheme is blocked.

/// Schemes permitted to reach the OS URL handler.
const ALLOWED_SCHEMES: [&str; 3] = ["http", "https", "mailto"];

/// Returns `true` iff `url` carries an explicit, allow-listed URI scheme.
pub fn is_allowed(url: &str) -> bool {
    scheme_of(url).is_some_and(|s| ALLOWED_SCHEMES.contains(&s.as_str()))
}

/// Extract the lowercased URI scheme per RFC 3986
/// (`ALPHA *( ALPHA / DIGIT / "+" / "-" / "." )` followed by `:`).
/// Returns `None` when there is no syntactically valid scheme.
fn scheme_of(url: &str) -> Option<String> {
    let url = url.trim();
    let colon = url.find(':')?;
    let scheme = &url[..colon];

    let mut chars = scheme.chars();
    let first = chars.next()?;
    if !first.is_ascii_alphabetic() {
        return None;
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')) {
        return None;
    }
    Some(scheme.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_web_and_mail_schemes() {
        assert!(is_allowed("http://example.com"));
        assert!(is_allowed("https://example.com/path?q=1#frag"));
        assert!(is_allowed("mailto:a@b.com"));
    }

    #[test]
    fn scheme_match_is_case_insensitive() {
        assert!(is_allowed("HTTPS://EXAMPLE.COM"));
        assert!(is_allowed("MailTo:a@b.com"));
    }

    #[test]
    fn blocks_dangerous_schemes() {
        assert!(!is_allowed("javascript:alert(1)"));
        assert!(!is_allowed("JavaScript:alert(1)"));
        assert!(!is_allowed("file:///etc/passwd"));
        assert!(!is_allowed("data:text/html;base64,PHNjcmlwdD4="));
        assert!(!is_allowed("vbscript:msgbox(1)"));
        assert!(!is_allowed("ftp://host/file"));
    }

    #[test]
    fn blocks_schemeless_and_relative() {
        assert!(!is_allowed(""));
        assert!(!is_allowed("example.com"));
        assert!(!is_allowed("/abs/path"));
        assert!(!is_allowed("./rel/path"));
        assert!(!is_allowed("#anchor"));
    }

    #[test]
    fn blocks_obfuscated_scheme_with_interior_whitespace() {
        // A scheme cannot contain whitespace; fail closed.
        assert!(!is_allowed("java\tscript:alert(1)"));
        assert!(!is_allowed("java script:alert(1)"));
    }

    #[test]
    fn leading_whitespace_is_trimmed_then_classified() {
        assert!(is_allowed("  https://example.com"));
        assert!(!is_allowed("  javascript:alert(1)"));
    }

    #[test]
    fn host_port_colon_does_not_confuse_scheme() {
        assert!(is_allowed("http://example.com:8080/x"));
    }
}
