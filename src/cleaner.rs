use std::{fs, path::Path, process::{Command, Stdio}};
use std::io::{BufRead, BufReader};
pub fn available(name: &str) -> bool { std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).any(|p| p.join(name).is_file()) }
pub fn step(program: &str, args: &[&str], log: &impl Fn(String)) -> bool {
    log(format!("$ {} {}", program, args.join(" ")));
    let mut cmd = Command::new(program);
    let child = cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
    match child {
        Ok(mut c) => { let stdout = c.stdout.take().unwrap(); let stderr = c.stderr.take().unwrap(); std::thread::scope(|s| { let (tx, rx) = std::sync::mpsc::channel(); let tx2 = tx.clone(); s.spawn(move || { for line in BufReader::new(stdout).lines().map_while(Result::ok) { let _ = tx.send(line); } }); s.spawn(move || { for line in BufReader::new(stderr).lines().map_while(Result::ok) { let _ = tx2.send(line); } }); for line in rx { log(line); } }); match c.wait() { Ok(status) if status.success() => { log("[OK]".into()); true }, other => { log(format!("[ERROR] {other:?}")); false } } },
        Err(e) => { log(format!("[ERROR] {e}")); false }
    }
}
pub fn cache(home: &Path, log: &impl Fn(String)) -> bool {
    let path = home.join(".cache");
    let result = (|| -> Result<bool, String> {
        let meta = match fs::symlink_metadata(&path) { Ok(m) => m, Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(true), Err(e) => return Err(e.to_string()) };
        if !meta.is_dir() || meta.file_type().is_symlink() { return Err("Cache is not a real directory".into()); }
        let canonical = path.canonicalize().map_err(|e| e.to_string())?;
        if canonical != home.canonicalize().map_err(|e| e.to_string())?.join(".cache") { return Err("Unexpected cache path".into()); }
        let mounts = fs::read_to_string("/proc/self/mountinfo").map_err(|e| e.to_string())?;
        for line in mounts.lines() { if let Some(m) = line.split_whitespace().nth(4) { let m = m.replace("\\040", " ").replace("\\011", "\t").replace("\\012", "\n").replace("\\134", "\\"); if Path::new(&m).starts_with(&canonical) { return Err("Mounted filesystem inside cache; refusing cleanup".into()); } } }
        let mut ok = true;
        for entry in fs::read_dir(&canonical).map_err(|e| e.to_string())? { let r = entry.and_then(|e| { let p = e.path(); if e.file_type()?.is_dir() { fs::remove_dir_all(p) } else { fs::remove_file(p) } }); if let Err(e) = r { log(format!("[ERROR] {e}")); ok = false; } }
        Ok(ok)
    })();
    match result { Ok(ok) => { log(if ok { "[OK] User cache cleaned" } else { "[ERROR] User cache partially cleaned" }.into()); ok }, Err(e) => { log(format!("[ERROR] {e}")); false } }
}


pub const HELPER: &str = "/usr/libexec/lin-clean-helper";
pub fn helper_available() -> bool {
    use std::os::unix::fs::MetadataExt;
    fs::symlink_metadata(HELPER).map(|m| m.is_file() && m.uid() == 0 && m.mode() & 0o022 == 0 && m.mode() & 0o111 != 0).unwrap_or(false)
        && Path::new("/usr/share/polkit-1/actions/io.github.linclean.cleanup.policy").is_file()
        && Path::new("/usr/bin/pkexec").is_file()
}
// One pkexec for all selected privileged operations. Missing results are failures,
// including when authorization is cancelled or the helper exits early.
pub fn privileged_batch(selected: [bool; 3], log: &(impl Fn(String) + Sync), mut started: impl FnMut(usize), mut finished: impl FnMut(usize, bool)) {
    let mask = selected.iter().enumerate().fold(0u8, |m, (i, v)| if *v { m | (1 << i) } else { m });
    if mask == 0 { return; }
    let mut done = [false; 3];
    let mut active = None;
    log("Requesting administrator authentication for selected system operations…".into());
    let child = if helper_available() {
        Command::new("/usr/bin/pkexec").arg(HELPER).arg(mask.to_string())
            .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
    } else { Err(std::io::Error::new(std::io::ErrorKind::NotFound, "Installed Lin Clean helper or policy unavailable")) };
    match child {
        Ok(mut child) => {
            let stdout = child.stdout.take().unwrap();
            let stderr = child.stderr.take().unwrap();
            std::thread::scope(|scope| {
                scope.spawn(|| { for line in BufReader::new(stderr).lines().map_while(Result::ok) { log(line); } });
                for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                    let parts: Vec<_> = line.split_whitespace().collect();
                    match parts.as_slice() {
                        ["START", index] => if let Ok(i) = index.parse::<usize>() {
                            if i < 3 && selected[i] && !done[i] && active.is_none() { active = Some(i); started(i); }
                        },
                        ["DONE", index, result] => if let Ok(i) = index.parse::<usize>() {
                            if i < 3 && active == Some(i) && !done[i] && (*result == "0" || *result == "1") {
                                done[i] = true; active = None; finished(i, *result == "1");
                            }
                        },
                        _ => log(format!("[WARNING] Unexpected helper response: {line}")),
                    }
                }
            });
            match child.wait() {
                Ok(s) if s.success() => {},
                Ok(s) if s.code() == Some(126) => log("[ERROR] Administrator authentication cancelled.".into()),
                Ok(s) if s.code() == Some(127) => log("[ERROR] Administrator authorization unavailable or denied.".into()),
                other => log(format!("[ERROR] Helper exit: {other:?}")),
            }
        }
        Err(e) => log(format!("[ERROR] {e}")),
    }
    for i in 0..3 { if selected[i] && !done[i] { finished(i, false); } }
}
