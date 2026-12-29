//! Coarse network-diagnostics host labels. Callers supply a non-empty lowercased host.

const HOSTS: [(&str, &str); 19] = [
    ("quark.cn", "quark"),
    ("uc.cn", "uc"),
    ("baidu.com", "baidu"),
    ("baidupcs.com", "baidu"),
    ("bdstatic.com", "baidu"),
    ("aliyundrive.com", "ali"),
    ("alipan.com", "ali"),
    ("aliyuncs.com", "ali"),
    ("115.com", "115"),
    ("115cdn.net", "115"),
    ("123pan.com", "123"),
    ("123pan.cn", "123"),
    ("123684.com", "123"),
    ("xunlei.com", "xunlei"),
    ("189.cn", "tianyi"),
    ("139.com", "yidong"),
    ("10086.cn", "yidong"),
    ("github.com", "github"),
    ("githubusercontent.com", "github"),
];

/// Known cloud-drive family, `ip` for literals, `local` for loopback, otherwise `other`.
pub fn host_label(lowercase: &str) -> &'static str {
    if lowercase.is_empty() {
        return "other";
    }
    if lowercase.starts_with("127.") || lowercase == "localhost" {
        return "local";
    }
    if lowercase
        .bytes()
        .all(|byte| byte.is_ascii_digit() || byte == b'.')
        || lowercase.contains(':')
    {
        return "ip";
    }
    for (domain, label) in HOSTS {
        if lowercase == domain || lowercase.ends_with(&format!(".{domain}")) {
            return label;
        }
    }
    "other"
}

/// Fixed exception-message keyword; `None` asks Java to use its redacting readable fallback.
pub fn reason_keyword(lowercase_message: &str) -> Option<&'static str> {
    if lowercase_message.contains("unexpected end of stream") {
        Some("eos")
    } else if lowercase_message.contains("timeout") || lowercase_message.contains("timed out") {
        Some("timeout")
    } else if lowercase_message.contains("canceled") || lowercase_message.contains("cancelled") {
        Some("canceled")
    } else if lowercase_message.contains("reset") {
        Some("reset")
    } else if lowercase_message.contains("refused") {
        Some("refused")
    } else if lowercase_message.contains("abort") {
        Some("abort")
    } else if lowercase_message.contains("unable to resolve")
        || lowercase_message.contains("no address")
    {
        Some("dns")
    } else if lowercase_message.contains("closed") {
        Some("closed")
    } else if lowercase_message.contains("handshake") || lowercase_message.contains("certificate") {
        Some("tls")
    } else if lowercase_message.is_empty() {
        Some("")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_ip_and_unknown_hosts_are_separated() {
        assert_eq!("local", host_label("localhost"));
        assert_eq!("local", host_label("127.0.0.1"));
        assert_eq!("ip", host_label("192.168.1.8"));
        assert_eq!("ip", host_label("2001:db8::1"));
        assert_eq!("other", host_label("example.com"));
        assert_eq!("other", host_label(""));
    }

    #[test]
    fn cloud_domains_match_exact_or_follow_a_dot() {
        assert_eq!("quark", host_label("drive.quark.cn"));
        assert_eq!("other", host_label("notquark.cn"));
        assert_eq!("other", host_label("notquark.cn.evil.test"));
        assert_eq!("baidu", host_label("pcs.baidupcs.com"));
        assert_eq!("github", host_label("raw.githubusercontent.com"));
        assert_eq!("other", host_label("mygithub.com"));
        assert_eq!("123", host_label("api.123pan.cn"));
    }

    #[test]
    fn exception_keywords_keep_their_java_priority() {
        assert_eq!(
            Some("eos"),
            reason_keyword("unexpected end of stream timeout")
        );
        assert_eq!(Some("timeout"), reason_keyword("read timed out reset"));
        assert_eq!(Some("canceled"), reason_keyword("request cancelled"));
        assert_eq!(Some("dns"), reason_keyword("unable to resolve host"));
        assert_eq!(Some("tls"), reason_keyword("certificate handshake failed"));
        assert_eq!(Some(""), reason_keyword(""));
        assert_eq!(None, reason_keyword("permission denied"));
    }

    #[test]
    fn remaining_exception_keywords_match_trimmed_substrings() {
        assert_eq!(Some("reset"), reason_keyword("connection reset"));
        assert_eq!(Some("refused"), reason_keyword("connection refused"));
        assert_eq!(Some("abort"), reason_keyword("aborted request"));
        assert_eq!(Some("closed"), reason_keyword("stream closed"));
        assert_eq!(None, reason_keyword("eos"));
    }
}
