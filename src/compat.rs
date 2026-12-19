//! The last Deadlock Steam build someone checked the app against, read from
//! `compat.json` on the repo's master branch.

const URL: &str =
    "https://raw.githubusercontent.com/melioooooo/cursed-apple-mod/master/compat.json";

#[derive(serde::Deserialize)]
struct Compat {
    tested_build: u64,
}

/// The tested build in the file's text; `None` for anything else (an HTML error page...).
pub fn parse(text: &str) -> Option<u64> {
    serde_json::from_str::<Compat>(text)
        .ok()
        .map(|c| c.tested_build)
}

/// The installed build is newer than the tested one. Unknown on either side: false.
pub fn untested(installed: &str, tested: Option<u64>) -> bool {
    matches!((installed.trim().parse::<u64>(), tested), (Ok(i), Some(t)) if i > t)
}

/// Off the UI thread. `None` when offline or the file is not there (before the
/// first push, or after a rename): the saved value stays, one log line.
pub fn fetch() -> Option<u64> {
    let url = std::env::var("CURSED_COMPAT_URL").unwrap_or_else(|_| URL.to_string());
    let text = crate::gamebanana::agent()
        .get(&url)
        .call()
        .and_then(|mut r| r.body_mut().with_config().limit(4096).read_to_string())
        .map_err(|e| crate::log::line(&format!("compat: {e}")))
        .ok()?;
    let found = parse(&text);
    if found.is_none() {
        crate::log::line("compat: nothing usable in the answer, keeping the saved build");
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_file() {
        assert_eq!(parse("{\"tested_build\": 27334807}"), Some(27334807));
        assert_eq!(parse("{\"tested_build\": 5, \"note\": \"x\"}"), Some(5));
        assert_eq!(parse("<html>404</html>"), None);
        assert_eq!(parse(""), None);
        assert_eq!(parse("{}"), None);
    }

    #[test]
    fn newer_build_is_untested() {
        assert!(untested("27334808", Some(27334807)));
        assert!(!untested("27334807", Some(27334807)));
        assert!(!untested("27334806", Some(27334807)));
        assert!(!untested("27334808", None));
        assert!(!untested("abc", Some(1)));
    }

    #[test]
    fn fetches_from_a_local_server() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for (n, stream) in listener.incoming().take(2).enumerate() {
                let mut s = stream.unwrap();
                let _ = s.read(&mut [0; 1024]);
                let reply = if n == 0 {
                    "HTTP/1.1 200 OK\r\nContent-Length: 26\r\nConnection: close\r\n\r\n{\"tested_build\": 27334900}"
                } else {
                    "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                };
                let _ = s.write_all(reply.as_bytes());
            }
        });
        // Only this test sets the variable.
        unsafe { std::env::set_var("CURSED_COMPAT_URL", format!("http://127.0.0.1:{port}/")) };
        assert_eq!(fetch(), Some(27334900));
        assert_eq!(fetch(), None);
    }
}
