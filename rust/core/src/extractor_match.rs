//! Extractor selection predicates. The extractors themselves stay on Android because they own
//! NewPipe, the Thunder SDK and the Force service.

pub fn youtube(host: &str) -> bool {
    host.contains("youtube.com") || host.contains("youtu.be")
}

pub fn torrent(url: &str) -> bool {
    !url.starts_with("magnet")
        && url
            .split(';')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .ends_with(".torrent")
}

pub fn thunder(url: &str) -> bool {
    url.contains("magnet:") || url.contains("thunder:") || url.contains("ed2k:") || torrent(url)
}

pub fn force(scheme: &str) -> bool {
    let lower = scheme.to_ascii_lowercase();
    if lower.contains("mitv") {
        return true;
    }
    let bytes = lower.as_bytes();
    bytes
        .windows(3)
        .any(|window| window[0] == b'p' && (b'2'..=b'9').contains(&window[1]) && window[2] == b'p')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn youtube_hosts_are_recognised() {
        assert!(youtube("www.youtube.com"));
        assert!(youtube("m.youtube.com"));
        assert!(youtube("youtu.be"));
        assert!(!youtube("notyoutube.example"));
        assert!(!youtube(""));
    }

    #[test]
    fn thunder_links_and_torrent_paths_are_recognised() {
        assert!(thunder("magnet:?xt=urn:btih:abc"));
        assert!(thunder("thunder://QUFodHRw"));
        assert!(thunder("ed2k://|file|x|1|hash|/"));
        assert!(thunder("https://a.example/x.torrent;name=y"));
        assert!(thunder("HTTPS://A.EXAMPLE/X.TORRENT"));
        assert!(!thunder("https://a.example/x.mp4"));
        assert!(!thunder("magnet.example/x.torrent"));
        assert!(!thunder(""));
    }

    #[test]
    fn force_schemes_are_recognised() {
        assert!(force("p2p"));
        assert!(force("P9P"));
        assert!(force("mitv"));
        assert!(force("MITV"));
        assert!(!force("p1p"));
        assert!(!force("http"));
        assert!(!force(""));
    }
}
