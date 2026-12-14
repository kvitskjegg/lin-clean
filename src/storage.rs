use std::{path::Path, process::Command};
#[derive(Clone, Copy)]
pub struct Disk { pub total: u64, pub used: u64, pub available: u64 }
pub fn disk() -> Result<Disk, String> {
    let out = Command::new("df").args(["-B1", "--output=size,used,avail", "/"]).env("LC_ALL", "C").output().map_err(|e| e.to_string())?;
    if !out.status.success() { return Err(String::from_utf8_lossy(&out.stderr).into_owned()); }
    let text = String::from_utf8_lossy(&out.stdout);
    let values: Vec<u64> = text.lines().last().unwrap_or("").split_whitespace().filter_map(|v| v.parse().ok()).collect();
    if values.len() != 3 || values[0] == 0 { return Err("Invalid disk statistics".into()); }
    Ok(Disk { total: values[0], used: values[1], available: values[2] })
}
pub fn human(n: u64) -> String {
    if n >= 1 << 30 { format!("{:.2} GiB", n as f64 / (1u64 << 30) as f64) }
    else if n >= 1 << 20 { format!("{:.2} MiB", n as f64 / (1u64 << 20) as f64) }
    else { format!("{:.2} KiB", n as f64 / 1024.0) }
}
pub fn folder_size(path: &Path) -> String {
    let out = Command::new("du").args(["-xsh", "--"]).arg(path).output();
    match out { Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).split_whitespace().next().unwrap_or("—").to_owned(), _ => "Unavailable".into() }
}
// Only report successful, read-only measurements. Allocated bytes are not
// a promise of reclaimable space (especially with Btrfs shared extents).
fn allocated(path: &Path) -> Result<u64, String> {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.is_dir() && !m.file_type().is_symlink() => {},
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        _ => return Err("Unavailable or not a real directory".into()),
    }
    let o = Command::new("du").args(["-xsB1", "--"]).arg(path).env("LC_ALL", "C").output().map_err(|e| e.to_string())?;
    if !o.status.success() { return Err("Not fully readable".into()); }
    String::from_utf8_lossy(&o.stdout).split_whitespace().next().and_then(|s| s.parse().ok()).ok_or_else(|| "Invalid size".into())
}
pub fn snapshot_info() -> String {
    match std::fs::read_dir("/.snapshots") {
        Ok(entries) => {
            let mut count = 0;
            for entry in entries {
                let Ok(e) = entry else { return "Policy managed (count unavailable)".into(); };
                if e.file_name().to_str().and_then(|s| s.parse::<u64>().ok()).is_some() && e.file_type().map(|t| t.is_dir()).unwrap_or(false) { count += 1; }
            }
            format!("{count} root snapshot directories")
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => "No root snapshot directory".into(),
        Err(_) => "Count requires access".into(),
    }
}
pub fn analysis(home: &Path, available: [bool; 4]) -> Vec<(String, String, String)> {
    let size = |p: &Path| allocated(p).map(human).unwrap_or_else(|_| "Unavailable".into());
    let mut rows = Vec::new();
    if available[0] { rows.push(("Package cache".into(), size(Path::new("/var/cache/zypp")), "Allocated cache size; actual Zypper cleanup may free less.".into())); }
    if available[1] { rows.push(("Old snapshots".into(), snapshot_info(), "Snapper retention policy decides what is removed. Shared Btrfs blocks prevent a reliable estimate.".into())); }
    if available[2] { rows.push(("Archived journal logs".into(), "Not estimated".into(), "Only archived logs older than 7 days are eligible; total journal size is not a reclaimable estimate.".into())); }
    rows.push(("User cache (optional)".into(), size(&home.join(".cache")), "Allocated cache size, not guaranteed freed space. Close applications before cleaning.".into()));
    if available[3] { rows.push(("Unused Flatpak runtimes".into(), "Not estimated".into(), "Only unused runtimes in the user installation are eligible.".into())); }
    rows
}

pub struct Folder { pub name: String, pub path: String, pub bytes: u64 }
pub fn folder_rows(path: &Path) -> (Vec<Folder>, u64, String) {
    let out = match Command::new("du").args(["-xB1", "-d1", "-0", "--"]).arg(path).env("LC_ALL", "C").output() {
        Ok(o) => o, Err(e) => return (vec![], 0, e.to_string()),
    };
    let mut rows = Vec::new(); let mut total = 0; let mut skipped = false;
    for record in out.stdout.split(|b| *b == 0).filter(|r| !r.is_empty()) {
        let Some(tab) = record.iter().position(|b| *b == b'\t') else { skipped = true; continue; };
        let Ok(n) = std::str::from_utf8(&record[..tab]).unwrap_or("").parse::<u64>() else { skipped = true; continue; };
        let Ok(p) = std::str::from_utf8(&record[tab+1..]) else { skipped = true; continue; };
        let p = Path::new(p);
        if p == path { total = n; continue; }
        if p.parent() != Some(path) { continue; }
        rows.push(Folder { name: p.file_name().unwrap_or_default().to_string_lossy().into_owned(), path: p.to_string_lossy().into_owned(), bytes: n });
    }
    rows.sort_by(|a,b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
    let note = if !out.status.success() || skipped { "Partial result — some entries could not be read or displayed." } else { "Allocated folder sizes; not guaranteed reclaimable space." };
    (rows, total, note.into())
}
