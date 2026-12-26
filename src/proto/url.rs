/// url -> (host, ssl, wrac) \
/// `127.0.0.1` -> `("127.0.0.1:42666", false, false)` \
/// `127.0.0.1:12345` -> `("127.0.0.1:12345", false, false)` \
/// `rac://127.0.0.1/` -> `("127.0.0.1:42666", false, false)` \
/// `racs://127.0.0.1/` -> `("127.0.0.1:42667", true, false)` \
/// `wrac://127.0.0.1/` -> `("127.0.0.1:52666", false, true)` \
/// `wracs://127.0.0.1/` -> `(127.0.0.1:52667, true, true)` \
pub fn parse_rac_url(url: &str) -> Option<(String, bool, bool)> {
    let (scheme, url) = url.split_once("://").unwrap_or(("rac", url));
    let (host, _) = url.split_once("/").unwrap_or((url, ""));
    match scheme.to_lowercase().as_str() {
        "rac" => Some((
            if host.contains(":") {
                host.to_string()
            } else {
                format!("{host}:42666")
            },
            false,
            false,
        )),
        "racs" => Some((
            if host.contains(":") {
                host.to_string()
            } else {
                format!("{host}:42667")
            },
            true,
            false,
        )),
        "wrac" => Some((
            if host.contains(":") {
                host.to_string()
            } else {
                format!("{host}:52666")
            },
            false,
            true,
        )),
        "wracs" => Some((
            if host.contains(":") {
                host.to_string()
            } else {
                format!("{host}:52667")
            },
            true,
            true,
        )),
        _ => None,
    }
}