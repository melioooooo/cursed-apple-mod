//! Play a sound preview with a player the system already has: nothing added
//! to the app's memory, and stopping is just ending that process.

use std::path::Path;
use std::process::{Child, Command, Stdio};

pub fn play(file: &Path) -> Option<Child> {
    let quiet = |mut command: Command| {
        command
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok()
    };
    if cfg!(windows) {
        let mut command = crate::local::helper("powershell");
        command.args(["-NoProfile", "-STA", "-Command"]).arg(format!(
            "Add-Type -AssemblyName PresentationCore; $p = New-Object System.Windows.Media.MediaPlayer; \
             $p.Open([uri]'{}'); $p.Play(); Start-Sleep 60",
            file.display().to_string().replace('\'', "''")
        ));
        return quiet(command);
    }
    [
        ("ffplay", &["-nodisp", "-autoexit"][..]),
        ("mpv", &["--no-video"][..]),
        ("pw-play", &[][..]),
        ("paplay", &[][..]),
    ]
    .into_iter()
    .find_map(|(program, args)| {
        let mut command = Command::new(program);
        command.args(args).arg(file);
        quiet(command)
    })
}
