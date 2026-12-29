//! Keeps only a JavaScript error's type and, for a missing global/function, its bare identifier.
//! Message text can quote addresses or titles, so it is never copied into the diagnostic log.

use std::sync::OnceLock;

use regex::Regex;

fn type_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(
            r"^[ \t\n\x0B\f\r]*(?:Uncaught[ \t\n\x0B\f\r]+)?((?:[A-Z][A-Za-z]{0,24})?Error)\b",
        )
        .expect("valid JS type pattern")
    })
}

fn not_defined_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(
            r#"(?:^|[ \t\n\x0B\f\r'"`:])([A-Za-z_$][A-Za-z0-9_$]{0,30})['"`]? is not defined"#,
        )
        .expect("valid not-defined pattern")
    })
}

fn not_function_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(
            r#"(?:^|[ \t\n\x0B\f\r'"`:.])([A-Za-z_$][A-Za-z0-9_$]{0,30})['"`]? is not a function"#,
        )
        .expect("valid not-function pattern")
    })
}

pub fn describe(message: Option<&str>) -> String {
    let Some(message) = message else {
        return String::new();
    };
    if message.is_empty() {
        return String::new();
    }
    let clipped: String = message.chars().take(400).collect();
    let first = clipped.split('\n').next().unwrap_or_default();
    let mut text = String::new();

    if let Some(found) = type_re().captures(first) {
        if let Some(value) = found.get(1) {
            text.push_str(" js=");
            text.push_str(value.as_str());
        }
    }

    if let Some(found) = not_defined_re().captures(first) {
        if let Some(value) = found.get(1) {
            text.push_str(" missing=");
            text.push_str(value.as_str());
        }
    } else if let Some(found) = not_function_re().captures(first) {
        if let Some(value) = found.get(1) {
            text.push_str(" notFunction=");
            text.push_str(value.as_str());
        }
    } else if text.is_empty() && first.to_lowercase().contains("module") {
        text.push_str(" js=module");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_error_type_and_a_missing_name_are_kept() {
        assert_eq!(
            " js=ReferenceError missing=net",
            describe(Some(
                "ReferenceError: net is not defined\n    at init (https://scripts.test/a.js:12:3)"
            ))
        );
        assert_eq!(
            " js=ReferenceError missing=dialog",
            describe(Some("Uncaught ReferenceError: 'dialog' is not defined"))
        );
        assert_eq!(
            " js=TypeError notFunction=openStream",
            describe(Some("TypeError: this.net.openStream is not a function"))
        );
        assert_eq!(
            " js=SyntaxError",
            describe(Some("SyntaxError: unexpected token in expression: '?'"))
        );
        assert_eq!(
            " js=module",
            describe(Some(
                "could not load module 'https://scripts.test/lib/crypto.js'"
            ))
        );
    }

    #[test]
    fn nothing_from_the_message_itself_leaves() {
        assert_eq!(
            " js=TypeError",
            describe(Some(
                "TypeError: cannot read property 'list' of https://private.test/api?token=abc 某部电影"
            ))
        );
        assert_eq!(
            " js=Error",
            describe(Some("Error: 登录失败 https://private.test"))
        );
        assert_eq!("", describe(Some("https://private.test/a.js failed")));
        assert_eq!("", describe(None));
        assert_eq!("", describe(Some("")));
        assert_eq!(
            " js=ReferenceError",
            describe(Some(
                "ReferenceError: https://private.test/x is not defined"
            ))
        );
    }
}
