//! Prefix rules that classify framework classes and reflection proxies before class-loader probing.

const SYSTEM_PREFIXES: [&str; 8] = [
    "java.",
    "javax.",
    "android.",
    "com.android.",
    "dalvik.",
    "libcore.",
    "sun.",
    "org.chromium.",
];

/// True when the class belongs to the framework or is a reflection proxy and must not be treated as
/// a source plugin.
pub fn is_system_or_proxy(name: &str) -> bool {
    SYSTEM_PREFIXES
        .iter()
        .any(|prefix| name.starts_with(prefix))
        || name.starts_with("$Proxy")
        || name.contains(".$Proxy")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn framework_prefixes_require_the_dotted_boundary() {
        for prefix in SYSTEM_PREFIXES {
            assert!(is_system_or_proxy(&format!("{prefix}Example")));
        }
        assert!(!is_system_or_proxy("javafx.Example"));
        assert!(!is_system_or_proxy("com.androidx.Example"));
        assert!(!is_system_or_proxy("com.example.android.Plugin"));
    }

    #[test]
    fn reflection_proxies_are_excluded() {
        assert!(is_system_or_proxy("$Proxy0"));
        assert!(is_system_or_proxy("com.example.$Proxy12"));
        assert!(!is_system_or_proxy("com.example.Proxy12"));
        assert!(!is_system_or_proxy("com.example.Foo$Proxy12"));
    }

    #[test]
    fn ordinary_names_need_class_loader_probing() {
        assert!(!is_system_or_proxy("csp_Foo"));
        assert!(!is_system_or_proxy(""));
    }
}
