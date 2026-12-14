mod cleaner;
mod storage;
use slint::{ComponentHandle, ModelRc, VecModel};
use std::rc::Rc;
use std::{path::PathBuf, thread};
slint::include_modules!();
fn home() -> PathBuf { PathBuf::from(std::env::var_os("HOME").expect("HOME is required")) }
fn config() -> PathBuf { std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".config")).join("lin-clean/theme") }
fn update(w: &slint::Weak<MainWindow>, f: impl FnOnce(MainWindow) + Send + 'static) { let _ = w.upgrade_in_event_loop(f); }
fn log(w: &slint::Weak<MainWindow>, s: String) { update(w, move |ui| { let mut old = ui.get_log().to_string(); old.push_str(&s); old.push('\n'); ui.set_log(old.into()); }); }
fn overview(w: &slint::Weak<MainWindow>) {
    match storage::disk() {
        Ok(d) => update(w, move |ui| { ui.set_disk(format!("{} used of {}  |  {} available", storage::human(d.used), storage::human(d.total), storage::human(d.available)).into()); ui.set_usage((d.used as f32 / d.total as f32).clamp(0.0, 1.0)); }),
        Err(e) => { log(w, format!("Disk statistics: {e}")); update(w, |ui| { ui.set_disk("Unavailable".into()); ui.set_usage(0.0); }); }
    }
    let h = storage::folder_size(&home()); let s = storage::snapshot_info();
    update(w, move |ui| { ui.set_home(h.into()); ui.set_snapshots(s.into()); });
}
fn refresh(ui: &MainWindow) { if ui.get_busy() { return; } ui.set_busy(true); ui.set_status("Checking storage…".into()); let w = ui.as_weak(); thread::spawn(move || { overview(&w); update(&w, |ui| { ui.set_busy(false); ui.set_status("Ready".into()); }); }); }
fn main() -> Result<(), slint::PlatformError> {
    if unsafe { libc::geteuid() } == 0 { eprintln!("Run Lin Clean as a regular user, not root."); return Ok(()); }
    let ui = MainWindow::new()?;
    let pk = cleaner::helper_available();
    if !pk { ui.set_log("System cleanup unavailable: install the Lin Clean helper and Polkit policy.\n".into()); }
    ui.set_has_zypper(pk && std::path::Path::new("/usr/bin/zypper").is_file()); ui.set_has_snapper(pk && std::path::Path::new("/usr/bin/snapper").is_file()); ui.set_has_journal(pk && std::path::Path::new("/usr/bin/journalctl").is_file()); ui.set_has_flatpak(cleaner::available("flatpak")); ui.set_has_filelight(cleaner::available("filelight"));
    ui.set_zypper(ui.get_has_zypper()); ui.set_snapper(ui.get_has_snapper()); ui.set_journal(ui.get_has_journal());
    if let Ok(t) = std::fs::read_to_string(config()) { if let Ok(i) = t.trim().parse::<i32>() { ui.global::<Theme>().set_index(i.clamp(0,3)); } }
    let w = ui.as_weak(); ui.on_save_theme(move |i| { let path = config(); if let Err(e) = std::fs::create_dir_all(path.parent().unwrap()).and_then(|_| std::fs::write(path, i.to_string())) { log(&w, format!("Theme save failed: {e}")); } });
    let w = ui.as_weak(); ui.on_refresh(move || { if let Some(ui) = w.upgrade() { refresh(&ui); } });
    let w = ui.as_weak(); ui.on_clear_log(move || { if let Some(ui) = w.upgrade() { ui.set_log("Log cleared.\n".into()); } });
    let w = ui.as_weak(); ui.on_filelight(move || { match std::process::Command::new("filelight").spawn() { Ok(mut child) => { thread::spawn(move || { let _ = child.wait(); }); }, Err(e) => log(&w, e.to_string()) } });
    let w = ui.as_weak(); ui.on_analyse_home(move || { if let Some(ui) = w.upgrade() {
        if ui.get_busy() { return; } ui.set_busy(true); ui.set_status("Analysing Home…".into()); ui.set_folder_note("Scanning…".into()); ui.set_folder_rows(ModelRc::default());
        let w = ui.as_weak(); thread::spawn(move || { let (rows, total, note) = storage::folder_rows(&home()); update(&w, move |ui| {
            let rows: Vec<FolderRow> = rows.into_iter().map(|r| FolderRow { name: r.name.into(), path: r.path.into(), size: storage::human(r.bytes).into(), fraction: if total > 0 { (r.bytes as f64 / total as f64).clamp(0.0, 1.0) as f32 } else { 0.0 } }).collect();
            ui.set_folder_rows(ModelRc::from(Rc::new(VecModel::from(rows)))); ui.set_folder_note(format!("{} allocated in Home · {}", storage::human(total), note).into()); ui.set_busy(false); ui.set_status("Ready".into());
        }); });
    } });
    let w = ui.as_weak(); ui.on_analyse_system(move || { if let Some(ui) = w.upgrade() {
        if ui.get_busy() { return; } ui.set_busy(true); ui.set_status("Analysing system…".into()); ui.set_analysis_rows(ModelRc::default());
        let available = [ui.get_has_zypper(), ui.get_has_snapper(), ui.get_has_journal(), ui.get_has_flatpak()];
        let w = ui.as_weak(); thread::spawn(move || { let rows = storage::analysis(&home(), available); update(&w, move |ui| {
            let rows: Vec<AnalysisRow> = rows.into_iter().map(|(name, size, detail)| AnalysisRow { name: name.into(), size: size.into(), detail: detail.into() }).collect();
            ui.set_analysis_rows(ModelRc::from(Rc::new(VecModel::from(rows)))); ui.set_busy(false); ui.set_status("Analysis complete".into());
        }); });
    } });
    let w = ui.as_weak(); ui.on_open_folder(move |path| {
        let path = PathBuf::from(path.as_str());
        if path.parent() != Some(home().as_path()) || !path.is_dir() { log(&w, "Folder is no longer available".into()); return; }
        let program = if cleaner::available("dolphin") { "dolphin" } else { "xdg-open" };
        match std::process::Command::new(program).arg(&path).spawn() { Ok(mut c) => { thread::spawn(move || { let _ = c.wait(); }); }, Err(e) => log(&w, format!("Open folder: {e}")) }
    });
    let w = ui.as_weak(); ui.on_copy_log(move || { if let Some(ui) = w.upgrade() {
        let contents = ui.get_log().to_string(); let w = ui.as_weak();
        thread::spawn(move || { use std::io::Write; use std::process::{Command, Stdio};
            let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
            let candidates = if wayland { ["wl-copy", "xclip", "xsel"] } else { ["xclip", "xsel", "wl-copy"] };
            let mut copied = false;
            for program in candidates { if !cleaner::available(program) { continue; }
                let mut cmd = Command::new(program); match program { "xclip" => { cmd.args(["-selection", "clipboard"]); }, "xsel" => { cmd.args(["--clipboard", "--input"]); }, _ => {} }
                if let Ok(mut child) = cmd.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
                    let written = child.stdin.take().map(|mut input| input.write_all(contents.as_bytes()).is_ok()).unwrap_or(false);
                    if child.wait().map(|s| s.success()).unwrap_or(false) && written { copied = true; break; }
                }
            }
            update(&w, move |ui| ui.set_status(if copied { "Log copied" } else { "Clipboard unavailable — select log text and press Ctrl+C" }.into()));
        });
    } });
    let w = ui.as_weak(); ui.on_clean(move || { if let Some(ui) = w.upgrade() {
        if ui.get_busy() { return; }
        let options = [ui.get_zypper() && ui.get_has_zypper(), ui.get_snapper() && ui.get_has_snapper(), ui.get_journal() && ui.get_has_journal(), ui.get_cache(), ui.get_flatpak() && ui.get_has_flatpak()];
        if !options.iter().any(|v| *v) { return; }
        ui.set_busy(true); ui.set_cleaning(true); ui.set_result(false); ui.set_completed(0); ui.set_failed(0); ui.set_total(options.iter().filter(|v| **v).count() as i32); ui.set_current_step("Preparing cleanup…".into()); ui.set_step_detail("Reading disk statistics".into()); ui.set_status("Cleaning…".into()); ui.set_before("—".into()); ui.set_after("—".into()); ui.set_reclaimed("—".into());
        let w = ui.as_weak(); thread::spawn(move || {
            let before = storage::disk().ok(); if let Some(d) = before { update(&w, move |ui| ui.set_before(storage::human(d.used).into())); }
            let emit = |s| log(&w, s);
            let mut completed = 0;
            let mut failed = 0;
            emit("Starting cleanup…".into());
            let steps = ["Cleaning package cache", "Cleaning old snapshots", "Cleaning archived journal logs", "Cleaning user cache", "Removing unused Flatpak runtimes"];
            let system = [options[0], options[1], options[2]];
            if system.iter().any(|v| *v) {
                update(&w, |ui| { ui.set_current_step("Waiting for administrator authentication…".into()); ui.set_step_detail("Authorize once to run the selected system operations.".into()); });
                cleaner::privileged_batch(system, &emit, |i| {
                    let name = steps[i];
                    update(&w, move |ui| { ui.set_current_step(name.into()); ui.set_step_detail("Working…".into()); });
                }, |i, ok| {
                    emit(format!("{}: {}", steps[i], if ok { "[OK]" } else { "[ERROR]" }));
                    completed += 1; if !ok { failed += 1; }
                    update(&w, move |ui| { ui.set_completed(completed); ui.set_failed(failed); });
                });
            }
            for (i, selected) in options.iter().enumerate().skip(3) {
                if !selected { continue; }
                let name = steps[i];
                update(&w, move |ui| { ui.set_current_step(name.into()); ui.set_step_detail("Working…".into()); });
                let ok = match i {
                    3 => cleaner::cache(&home(), &emit),
                    4 => cleaner::step("flatpak", &["uninstall", "--user", "--unused", "-y"], &emit),
                    _ => unreachable!(),
                };
                completed += 1;
                if !ok { failed += 1; }
                update(&w, move |ui| { ui.set_completed(completed); ui.set_failed(failed); });
            }
            update(&w, |ui| { ui.set_current_step("Updating storage overview…".into()); ui.set_step_detail("Measuring disk space and scanning folders".into()); });
            let after = storage::disk().ok();
            if let Some(d) = after { update(&w, move |ui| ui.set_after(storage::human(d.used).into())); }
            if let (Some(b), Some(a)) = (before, after) { let diff = if a.used <= b.used { format!("{} freed", storage::human(b.used-a.used)) } else { format!("{} more used", storage::human(a.used-b.used)) }; update(&w, move |ui| ui.set_reclaimed(diff.into())); }
            overview(&w);
            let status = if failed == 0 { "Cleanup finished" } else { "Finished with errors — see log" };
            emit(status.into()); update(&w, move |ui| { ui.set_status(status.into()); ui.set_success(failed == 0); ui.set_cleaning(false); ui.set_busy(false); ui.set_result(true); });
        });
    } });
    refresh(&ui); ui.run()
}
