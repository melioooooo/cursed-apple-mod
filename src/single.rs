//! One window per user: a second launch wakes the running app, hands it its
//! 1-click link if it has one, and exits.
//! The running app listens on a loopback port written to its data folder;
//! a reply check keeps a stale port owned by something else from counting.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

const HELLO: &str = "cursed-apple-mod show";
const REPLY: &str = "ok";

/// `None` when another instance answered (it now shows its window and got
/// `link`): exit. Otherwise the listener this instance must hand to [`listen`].
// ponytail: two launches in the same instant can both win; a lock file closes
// that gap if it ever matters.
pub fn claim(data: &Path, link: Option<&str>) -> Option<TcpListener> {
    let file = data.join("instance.port");
    if let Some(port) = std::fs::read_to_string(&file)
        .ok()
        .and_then(|s| s.trim().parse::<u16>().ok())
        && wake(port, link.unwrap_or(""))
    {
        return None;
    }
    // If the port cannot be opened or saved, run anyway: just not single.
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).ok()?;
    if let Ok(addr) = listener.local_addr() {
        let _ = std::fs::create_dir_all(data);
        let _ = std::fs::write(&file, addr.port().to_string());
    }
    Some(listener)
}

fn wake(port: u16, link: &str) -> bool {
    let ask = || -> std::io::Result<bool> {
        let timeout = Duration::from_millis(500);
        let mut stream =
            TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), timeout)?;
        stream.set_read_timeout(Some(timeout))?;
        writeln!(stream, "{HELLO} {}", link.replace('\n', ""))?;
        let mut line = String::new();
        BufReader::new(stream).read_line(&mut line)?;
        Ok(line.trim() == REPLY)
    };
    ask().unwrap_or(false)
}

/// Answer later launches on a background thread; `show` runs for each one
/// with the link it was given ("" for none).
pub fn listen(listener: TcpListener, show: impl Fn(String) + Send + 'static) {
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
            let mut line = String::new();
            let Ok(mut reader) = stream.try_clone().map(BufReader::new) else {
                continue;
            };
            if reader.read_line(&mut line).is_ok()
                && let Some(link) = line.trim_end().strip_prefix(HELLO)
            {
                let _ = writeln!(&stream, "{REPLY}");
                show(link.trim().to_string());
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn second_launch_wakes_the_first() {
        let tmp = tempfile::tempdir().unwrap();
        let first = claim(tmp.path(), None).expect("first launch owns the port");
        let (tx, rx) = mpsc::channel();
        listen(first, move |link| tx.send(link).unwrap());

        assert!(claim(tmp.path(), None).is_none(), "second launch must exit");
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), "");
        assert!(claim(tmp.path(), Some("cursed-apple-mod:x")).is_none());
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(2)).unwrap(),
            "cursed-apple-mod:x"
        );
    }

    #[test]
    fn stale_port_file_is_ignored() {
        let tmp = tempfile::tempdir().unwrap();
        // A port that something else owns and that never answers our hello.
        let squatter = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = squatter.local_addr().unwrap().port();
        std::fs::write(tmp.path().join("instance.port"), port.to_string()).unwrap();
        std::thread::spawn(move || {
            for s in squatter.incoming().flatten() {
                drop(s);
            }
        });
        assert!(claim(tmp.path(), None).is_some());
    }
}
