// GPL-3.0-or-later. Privileged, fixed-purpose cleanup helper.
use std::io::{self, Write};
use std::process::{Command, Stdio};

fn event(text: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    writeln!(out, "{text}")?;
    out.flush()
}

fn main() -> std::process::ExitCode {
    // Accept exactly one canonical mask, and no arbitrary command arguments.
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mask = match args.as_slice() {
        [arg] => match arg.to_str() {
            Some("1") => 1, Some("2") => 2, Some("3") => 3,
            Some("4") => 4, Some("5") => 5, Some("6") => 6, Some("7") => 7,
            _ => return std::process::ExitCode::from(2),
        },
        _ => return std::process::ExitCode::from(2),
    };
    if unsafe { libc::geteuid() } != 0 {
        eprintln!("Lin Clean helper requires administrator authorization.");
        return std::process::ExitCode::from(2);
    }
    if std::env::set_current_dir("/").is_err() { return std::process::ExitCode::from(2); }
    let steps: [(&str, &[&str]); 3] = [
        ("/usr/bin/zypper", &["clean", "--all"]),
        ("/usr/bin/snapper", &["cleanup", "number"]),
        ("/usr/bin/journalctl", &["--vacuum-time=7d"]),
    ];
    let mut failed = false;
    for (i, (program, args)) in steps.iter().enumerate() {
        if mask & (1 << i) == 0 { continue; }
        if event(&format!("START {i}")).is_err() { return std::process::ExitCode::FAILURE; }
        eprintln!("$ {program} {}", args.join(" "));
        // Only the helper writes protocol messages to stdout. Child output
        // goes to stderr, so command output cannot forge progress events.
        let result = Command::new(program).args(*args)
            .env_clear().env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin")
            .env("HOME", "/root").env("LANG", "C.UTF-8")
            .stdin(Stdio::null()).output();
        let ok = match result {
            Ok(out) => {
                let _ = io::stderr().write_all(&out.stdout);
                let _ = io::stderr().write_all(&out.stderr);
                if !out.status.success() { eprintln!("[ERROR] {}", out.status); }
                out.status.success()
            }
            Err(e) => { eprintln!("[ERROR] {e}"); false }
        };
        failed |= !ok;
        if event(&format!("DONE {i} {}", if ok { 1 } else { 0 })).is_err() { return std::process::ExitCode::FAILURE; }
    }
    if failed { std::process::ExitCode::FAILURE } else { std::process::ExitCode::SUCCESS }
}
