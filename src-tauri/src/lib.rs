// Monti — mount your clouds. A friendly GUI for rclone.
//
// Architecture: this backend manages an `rclone rcd` daemon (the "engine",
// see engine.rs) and proxies JSON-RPC calls to it. The frontend never
// talks to rclone directly and never sees the RC credentials.

mod boot;
mod config_lock;
mod engine;
mod places;
mod render;
mod sync;
mod watch;

use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    thread,
    time::Duration,
};

use serde::Serialize;
use serde_json::{json, Value};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, RunEvent, State, WindowEvent,
};

use engine::{
    app_bin_dir, build_vfs_opt, detach_child, engine_alive, find_rclone, log_line, rc_raw,
    restart_engine_preserving_mounts, save_engine_file, start_engine_locked, stop_engine_locked,
    Engine, EngineState, MountEntry,
};

/// Runtime toggles shared between the window-event handler and commands.
struct Flags {
    /// Closing the window hides to tray instead of quitting (only honored
    /// when the tray actually built — see `tray_ok`).
    close_to_tray: AtomicBool,
    /// Whether the system tray icon was created successfully. On Linux this
    /// needs a StatusNotifier host (present on KDE/GNOME with extension).
    tray_ok: AtomicBool,
    /// Quitting leaves mounted drives (and the engine) running; the next
    /// Monti session re-adopts the engine via the state file.
    keep_mounts: AtomicBool,
    /// Mounted drives get a place of their own in the file manager's
    /// sidebar. The interface holds the preference and hands it over at
    /// startup, the same way it does for the two above.
    sidebar: AtomicBool,
}

/// The in-flight authorization: which flow holds the slot, and the jobid of
/// its current step on the daemon. Kept separately so the Cancel button can
/// stop that job while the config state machine is still polling.
///
/// The flow number matters. Clearing the slot unconditionally at the end let
/// a flow that had already been cancelled wipe the claim of the one the
/// person started right after it — leaving that second flow uncancellable
/// and its rclone job holding the OAuth port until it timed out.
#[derive(Clone, Copy, PartialEq)]
struct AuthClaim {
    flow: u64,
    jobid: u64,
}
struct AuthState(Mutex<Option<AuthClaim>>);
static NEXT_AUTH_FLOW: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

// ---------- system mounts ----------

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SystemMount {
    remote: String,
    mount_point: String,
}

/// All rclone FUSE mounts on the machine, including ones created outside
/// Monti (systemd units, manual `rclone mount`, another instance).
fn read_proc_mounts() -> Vec<SystemMount> {
    let Ok(data) = fs::read_to_string("/proc/mounts") else {
        return Vec::new();
    };
    data.lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let src = fields.next()?;
            let mount_point = fields.next()?;
            if fields.next()? != "fuse.rclone" {
                return None;
            }
            Some(SystemMount {
                remote: src.split(':').next()?.to_string(),
                // /proc/mounts octal-escapes spaces and tabs
                mount_point: engine::unescape_mount(mount_point),
            })
        })
        .collect()
}

#[tauri::command(async)]
fn list_system_mounts() -> Vec<SystemMount> {
    read_proc_mounts()
}

/// Resolve a mount point the way /proc/mounts writes it, without ever
/// touching the mounted filesystem itself: only the parent directory is
/// canonicalized, so a hung or dead FUSE mount cannot block the caller.
fn canonical_mount_point(point: &str) -> String {
    let path = Path::new(point);
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => fs::canonicalize(parent)
            .map(|p| p.join(name).to_string_lossy().into_owned())
            .unwrap_or_else(|_| point.to_string()),
        _ => point.to_string(),
    }
}

/// Drives Monti mounted that are not mounted any more — someone ran
/// `fusermount -u` in a terminal, or the mount died. Neither the app nor the
/// engine is told: rclone drops such a mount from its list without a word,
/// so the drive keeps looking mounted in a window nobody reloaded, and the
/// folder is quietly empty.
///
/// Only Monti's own record can answer this, and a drive is reported once —
/// the record is dropped with it, so an engine restart does not resurrect a
/// mount the person deliberately took down.
///
/// The folder comes back with the name, because putting the drive back is
/// what happens next for a drive that mounts by itself, and the folder it
/// lived in is half of that.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct LostMount {
    name: String,
    mount_point: String,
}

#[tauri::command]
async fn lost_mounts(
    app: AppHandle,
    state: State<'_, EngineState>,
) -> Result<Vec<LostMount>, String> {
    let (port, pass, recorded) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone(), eng.mounts.clone())
    };
    if recorded.is_empty() {
        return Ok(Vec::new());
    }
    let listed = engine::rc_raw_with_timeout(port, &pass, "mount/listmounts", &json!({}), 5)?;
    let by_engine: HashSet<String> = listed
        .get("mountPoints")
        .and_then(Value::as_array)
        .map(|points| {
            points
                .iter()
                .filter_map(|m| m.get("MountPoint").and_then(Value::as_str))
                .map(canonical_mount_point)
                .collect()
        })
        .unwrap_or_default();
    let by_kernel: HashSet<String> = read_proc_mounts()
        .iter()
        .map(|m| canonical_mount_point(&m.mount_point))
        .collect();

    let gone: Vec<String> = recorded
        .iter()
        .filter(|(_, entry)| {
            let point = canonical_mount_point(&entry.mount_point);
            !by_engine.contains(&point) || !by_kernel.contains(&point)
        })
        .map(|(fs, _)| fs.clone())
        .collect();
    if gone.is_empty() {
        return Ok(Vec::new());
    }
    let points: Vec<(String, String)> = {
        let mut eng = state.0.lock().unwrap();
        let points = gone
            .iter()
            .filter_map(|fs| eng.mounts.remove(fs).map(|e| (fs.clone(), e.mount_point)))
            .collect();
        let _ = engine::save_engine_file(&app, &eng);
        points
    };
    // The folder is not a drive any more, so it is not a place either.
    for (_, point) in &points {
        sidebar_forget(&app, point);
    }
    for fs in &gone {
        log_line(
            &app,
            &format!("{fs} is no longer mounted (unmounted outside Monti)"),
        );
    }
    // "gdrive:" and, for a local remote, "gdrive:." — the name is what comes
    // before the colon either way.
    Ok(points
        .into_iter()
        .map(|(fs, mount_point)| LostMount {
            name: fs.split(':').next().unwrap_or(&fs).to_string(),
            mount_point,
        })
        .collect())
}

// ---------- opening folders and links ----------

/// Hand a folder or link to the desktop's handler.
///
/// Done here rather than through tauri-plugin-opener because inside an
/// AppImage the bundled `xdg-open` (1.1.3) wins the PATH lookup, and its
/// KDE branch only knows session versions 4 and 5 — on Plasma 6 it matches
/// nothing, runs no command and reports success, so folders and links
/// silently never opened. `detach_child` strips the AppImage entries from
/// PATH, so the system xdg-open is used and the child outlives Monti.
///
/// The token, when there is one, travels in the environment the child
/// inherits: that is how an application started this way is allowed to
/// raise its window.
fn spawn_opener(target: &str, token: Option<&str>) -> Result<(), String> {
    let mut cmd = Command::new("xdg-open");
    cmd.arg(target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(token) = token {
        // Two names for one thing: Wayland reads the first, X11 the second,
        // and an application on either ignores the name it does not know.
        cmd.env("XDG_ACTIVATION_TOKEN", token);
        cmd.env("DESKTOP_STARTUP_ID", token);
    }
    detach_child(&mut cmd);
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("could not run xdg-open: {e}"))?;
    // xdg-open returns as soon as it has handed the target over; reap it
    // so it doesn't linger as a zombie.
    thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Open a folder in the file manager. Directories only: pointing xdg-open
/// at a file would let a `.desktop` file execute instead of being shown.
///
/// A file manager that is already running has the same trouble a browser
/// has — it opens the folder in a window that stays where it was — so this
/// carries the activation token too.
#[tauri::command(async)]
fn open_folder(app: AppHandle, path: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    if !p.is_dir() {
        return Err(format!("{path} is not a folder"));
    }
    let token = fresh_activation_token(&app);
    spawn_opener(&p.display().to_string(), token.as_deref())
}

/// A token from the compositor, asked for at the moment of the press.
///
/// Handing a link over is the easy half. The half that fails is the other
/// window coming forward: on Wayland a window may only be raised by
/// whoever carries an activation token, the compositor gives one to the
/// application the person is using right now, and it is good for one use.
///
/// This used to read `XDG_ACTIVATION_TOKEN` out of Monti's own environment.
/// Measured on COSMIC, 19.11.2026: the variable is not there at all when
/// Monti is started from a menu, an autostart or its tray — so no token was
/// ever sent, and nothing was ever raised. What that looked like was a link
/// that worked when no browser was running (one starting up takes the focus
/// by itself) and did nothing when one was, which is why it was first
/// noticed in the middle of adding a Google key: the browser was already
/// open from signing in.
///
/// GTK is the piece that knows how to ask — xdg-activation on Wayland,
/// startup notification on X11 — so one call covers both, on whichever
/// desktop is running. `None` is a fair answer: the link still opens, just
/// without the raise, which is where this started.
fn fresh_activation_token(app: &AppHandle) -> Option<String> {
    let window = app.get_webview_window("main")?;
    let (tx, rx) = std::sync::mpsc::channel();
    // GTK may only be touched from the thread its main loop runs on, and a
    // command does not run there.
    app.run_on_main_thread(move || {
        use gtk::prelude::*;
        let token = window.gtk_window().ok().and_then(|w| {
            let context = w.display().app_launch_context()?;
            // Naming the handler is how the compositor can tell which
            // application it is being asked to let through.
            let handler = gtk::gio::AppInfo::default_for_uri_scheme("https")?;
            context.startup_notify_id(&handler, &[]).map(String::from)
        });
        let _ = tx.send(token);
    })
    .ok()?;
    // Asking goes over the Wayland connection. A desktop that never answers
    // must not leave the button hanging.
    rx.recv_timeout(Duration::from_secs(2)).ok().flatten()
}

/// Ask the desktop portal to open a link.
///
/// `xdg-open` does reach the browser — it hands the URL over and the browser
/// does load it. What it cannot do on Wayland is bring that window forward:
/// raising a window needs an activation token, and a program launched from a
/// shell has none to give. The tab appears behind everything and the button
/// looks dead, which is exactly how this was reported on COSMIC.
///
/// The portal is the mechanism that owns this: it runs inside the session,
/// it is what Flatpak applications already use, and every desktop that
/// matters ships a backend for it. Where there is none, the caller falls
/// back to `xdg-open` and the link still opens, just without the raise.
fn portal_open_uri(uri: &str, token: Option<&str>) -> Result<(), String> {
    use zbus::zvariant::Value;
    let conn = zbus::blocking::Connection::session().map_err(|e| e.to_string())?;
    let mut options: HashMap<&str, Value> = HashMap::new();
    // The token is what lets the portal raise the window without being
    // accused of stealing focus. Asked for just now — see
    // `fresh_activation_token`, which explains why it cannot be kept.
    if let Some(token) = token.filter(|t| !t.is_empty()) {
        options.insert("activation_token", Value::new(token.to_owned()));
    }
    conn.call_method(
        Some("org.freedesktop.portal.Desktop"),
        "/org/freedesktop/portal/desktop",
        Some("org.freedesktop.portal.OpenURI"),
        "OpenURI",
        // (parent_window, uri, options) — no parent: Monti's window is not
        // the one that should be blocked while a browser starts.
        &("", uri, options),
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

/// Open an https link in the browser. Only https, so a crafted link can't
/// reach file:// or a custom scheme handler.
#[tauri::command(async)]
fn open_link(app: AppHandle, url: String) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("only https links can be opened".into());
    }
    // One token for both attempts: the portal refusing the call does not
    // spend it.
    let token = fresh_activation_token(&app);
    match portal_open_uri(&url, token.as_deref()) {
        Ok(()) => Ok(()),
        // Both ways failing is worth both reasons: "could not run xdg-open"
        // alone sends people looking in the wrong place.
        Err(portal) => spawn_opener(&url, token.as_deref())
            .map_err(|direct| format!("the desktop portal said: {portal}; and {direct}")),
    }
}

// ---------- commands ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EngineStatus {
    rclone_found: bool,
    rclone_path: Option<String>,
    version: Option<String>,
    engine_running: bool,
}

#[tauri::command]
async fn engine_status(
    app: AppHandle,
    state: State<'_, EngineState>,
) -> Result<EngineStatus, String> {
    let rclone = find_rclone(&app);
    let version = rclone.as_ref().and_then(|p| {
        Command::new(p)
            .arg("version")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| s.lines().next().map(str::to_string))
    });
    let mut eng = state.0.lock().unwrap();
    let running = engine_alive(&mut eng);
    Ok(EngineStatus {
        rclone_found: rclone.is_some(),
        rclone_path: rclone.map(|p| p.display().to_string()),
        version,
        engine_running: running,
    })
}

/// Download the latest rclone build into the app data dir — this is what
/// makes Monti "just install and click" on distros without rclone.
#[tauri::command]
async fn install_rclone(app: AppHandle) -> Result<String, String> {
    let arch = match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        other => return Err(format!("unsupported architecture: {other}")),
    };
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(600))
        .build();
    let fetch_text = |url: &str| -> Result<String, String> {
        agent
            .get(url)
            .call()
            .map_err(|e| format!("download failed: {e}"))?
            .into_string()
            .map_err(|e| e.to_string())
    };

    // Resolve the concrete version so the archive can be verified against
    // its published SHA256SUMS — "current" has no stable checksum entry.
    let version = fetch_text("https://downloads.rclone.org/version.txt")?;
    let version = version
        .trim()
        .strip_prefix("rclone ")
        .map(str::to_string)
        .ok_or("unexpected version.txt format")?;
    let file_name = format!("rclone-{version}-linux-{arch}.zip");
    let resp = agent
        .get(&format!(
            "https://downloads.rclone.org/{version}/{file_name}"
        ))
        .call()
        .map_err(|e| format!("download failed: {e}"))?;
    let total = resp
        .header("Content-Length")
        .and_then(|s| s.parse::<u64>().ok());
    // Stream in chunks so the UI can show progress instead of freezing on
    // a 20 MB read.
    let mut reader = resp.into_reader().take(200 * 1024 * 1024);
    let mut bytes = Vec::new();
    let mut buf = [0u8; 128 * 1024];
    let mut last_percent = -1i64;
    let mut last_bytes = 0usize;
    loop {
        let n = std::io::Read::read(&mut reader, &mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        bytes.extend_from_slice(&buf[..n]);
        // Emit on every whole percent, or every megabyte when the server
        // didn't send a length.
        let due = match total {
            Some(t) if t > 0 => {
                let percent = (bytes.len() as u64 * 100 / t) as i64;
                let due = percent != last_percent;
                last_percent = percent;
                due
            }
            _ => bytes.len() - last_bytes >= 1024 * 1024,
        };
        if due {
            last_bytes = bytes.len();
            let _ = app.emit(
                "engine-download",
                json!({ "downloaded": bytes.len(), "total": total }),
            );
        }
    }

    let sums = fetch_text(&format!(
        "https://downloads.rclone.org/{version}/SHA256SUMS"
    ))?;
    let expected = sums
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            Some((it.next()?, it.next()?))
        })
        .find(|(_, name)| *name == file_name)
        .map(|(hash, _)| hash.to_lowercase())
        .ok_or("checksum for the downloaded archive not found in SHA256SUMS")?;
    let actual = {
        use sha2::{Digest, Sha256};
        format!("{:x}", Sha256::digest(&bytes))
    };
    if actual != expected {
        return Err("downloaded rclone failed checksum verification — try again later".into());
    }

    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let bin_dir = app_bin_dir(&app)?;
    fs::create_dir_all(&bin_dir).map_err(|e| e.to_string())?;
    let target = bin_dir.join("rclone");

    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        // zip 9 hands the name back as a Result: an entry can carry a name
        // that is not valid UTF-8. The borrow ends with the statement, which
        // it has to — the entry is read mutably a few lines down.
        let is_rclone = entry
            .name()
            .map_err(|e| e.to_string())?
            .ends_with("/rclone");
        if is_rclone {
            // Unpack next to the target and rename into place so a crash or
            // full disk never leaves a half-written binary at the final path.
            let tmp = bin_dir.join("rclone.download");
            let mut out = fs::File::create(&tmp).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
            out.sync_all().map_err(|e| e.to_string())?;
            drop(out);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755))
                    .map_err(|e| e.to_string())?;
            }
            fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
            return Ok(target.display().to_string());
        }
    }
    Err("rclone binary not found inside the downloaded archive".into())
}

#[tauri::command]
async fn start_engine(app: AppHandle, state: State<'_, EngineState>) -> Result<(), String> {
    let mut eng = state.0.lock().unwrap();
    start_engine_locked(&app, &mut eng)
}

/// Cheap liveness probe for the UI's health poller. The RC call runs
/// WITHOUT holding the engine lock (a dead socket would otherwise queue
/// every other command behind its timeout) and with a short timeout.
#[tauri::command]
async fn engine_health(state: State<'_, EngineState>) -> Result<bool, String> {
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    if port == 0 {
        return Ok(false);
    }
    let alive = engine::rc_raw_with_timeout(port, &pass, "rc/noop", &json!({}), 3).is_ok();
    if !alive {
        // Reap the child handle so a later start doesn't think it's alive.
        let mut eng = state.0.lock().unwrap();
        if let Some(child) = &mut eng.child {
            if !matches!(child.try_wait(), Ok(None)) {
                eng.child = None;
            }
        }
    }
    Ok(alive)
}

/// Bring a dead engine back and remount everything the user had, with
/// the exact vfs options recorded in engine.json. Deliberately manual
/// (a button, not an auto-loop): a broken config would otherwise cause
/// an endless restart cycle behind the user's back.
#[tauri::command]
async fn restart_engine(app: AppHandle, state: State<'_, EngineState>) -> Result<(), String> {
    log_line(&app, "manual engine restart requested");
    restart_engine_preserving_mounts(&app, &state)
}

/// Hand the engine the password for a password-protected rclone config.
///
/// rclone reads its config lazily, so the daemon is already up and answering
/// by the time anyone discovers the config is locked — the password can only
/// reach it through a restart. It is checked here, against the config, so a
/// typo is answered by the dialog the person is still looking at instead of
/// turning into an empty drive list a moment later.
#[tauri::command]
async fn unlock_config(
    app: AppHandle,
    state: State<'_, EngineState>,
    password: String,
) -> Result<(), String> {
    if password.is_empty() {
        return Err("Enter the password that unlocks your rclone config.".into());
    }
    let previous = {
        let mut eng = state.0.lock().unwrap();
        let previous = eng.config_pass.take();
        eng.config_pass = Some(password);
        previous
    };
    // A restart that fails must not cost the password that was working: the
    // `?` here used to skip the rollback below, leaving the daemon holding a
    // guess and the good password gone from memory.
    if let Err(e) = restart_engine_preserving_mounts(&app, &state) {
        {
            let mut eng = state.0.lock().unwrap();
            eng.config_pass = previous;
        }
        let _ = restart_engine_preserving_mounts(&app, &state);
        return Err(e);
    }
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    match rc_raw(port, &pass, "config/dump", &json!({})) {
        Ok(_) => {
            // Never the password itself, and not even its length.
            log_line(&app, "rclone config unlocked");
            Ok(())
        }
        Err(e) => {
            // A wrong guess must not cost a password that was working, so
            // put back whatever was there and leave the daemon holding it.
            {
                let mut eng = state.0.lock().unwrap();
                eng.config_pass = previous;
            }
            let _ = restart_engine_preserving_mounts(&app, &state);
            // The marker, not prose: the dialog translates it with the
            // rest of the interface.
            Err(e)
        }
    }
}

/// Where rclone's config lives, and whether it is under a password. The
/// settings page asks this to decide which of the two halves it shows.
#[tauri::command]
async fn config_encryption(app: AppHandle) -> Result<Value, String> {
    let rclone = find_rclone(&app).ok_or("rclone is not installed yet")?;
    let path =
        config_lock::config_file(&rclone).ok_or("rclone did not say where its config file is")?;
    Ok(json!({
        "path": path.display().to_string(),
        "exists": path.exists(),
        "encrypted": config_lock::is_encrypted(&path),
    }))
}

/// The last thing rclone said, without the timestamp it says it at.
fn last_word(stderr: &str) -> String {
    stderr
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .map(|line| match line.find(": ") {
            Some(cut) => line[cut + 2..].trim().to_string(),
            None => line.trim().to_string(),
        })
        .unwrap_or_else(|| "rclone refused, without saying why".into())
}

/// Run one `rclone config encryption …`. Passwords reach it only through
/// the environment — `ps` shows every argument on this machine to every
/// process of this user, and a config password is exactly what must not be
/// in that list.
fn run_encryption(app: &AppHandle, sub: &str, vars: &[(&str, &str)]) -> Result<(), String> {
    let rclone = find_rclone(app).ok_or("rclone is not installed yet")?;
    let mut cmd = Command::new(&rclone);
    cmd.args(["config", "encryption", sub])
        .env("RCLONE_ASK_PASSWORD", "false")
        .stdin(Stdio::null());
    // What the person happens to have exported must not answer instead of
    // us: a leftover RCLONE_PASSWORD_COMMAND takes precedence over the
    // password below, and RCLONE_PASSWORD_CHANGE would have our own helper
    // hand back the wrong one of the two.
    for leftover in [
        "RCLONE_CONFIG_PASS",
        "RCLONE_PASSWORD_COMMAND",
        "RCLONE_PASSWORD_CHANGE",
    ] {
        cmd.env_remove(leftover);
    }
    for (name, value) in vars {
        cmd.env(name, value);
    }
    engine::clean_appimage_env(&mut cmd);
    let out = cmd
        .output()
        .map_err(|e| format!("could not run rclone: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&out.stderr);
    if said.to_lowercase().contains("unable to decrypt") {
        // The marker, not prose: the dialog translates it with the rest of
        // the interface.
        return Err(engine::CONFIG_LOCKED_BAD.to_string());
    }
    Err(last_word(&said))
}

/// Hand the running daemon the password the config now has.
///
/// `config/unlock` answers `{}` to a wrong password exactly as cheerfully as
/// to a right one, so the proof cannot be its reply — it has to be a read
/// that only succeeds once the config has actually opened.
fn unlock_daemon(state: &State<'_, EngineState>, password: &str) -> Result<(), String> {
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    rc_raw(
        port,
        &pass,
        "config/unlock",
        &json!({ "configPassword": password }),
    )?;
    rc_raw(port, &pass, "config/dump", &json!({})).map(|_| ())
}

/// The config file this is all about, and a refusal if it is already in the
/// state the caller is trying to put it in.
fn config_for_change(app: &AppHandle, want_encrypted: bool) -> Result<PathBuf, String> {
    let rclone = find_rclone(app).ok_or("rclone is not installed yet")?;
    let path =
        config_lock::config_file(&rclone).ok_or("rclone did not say where its config file is")?;
    if !path.exists() {
        return Err("There is no rclone config on this computer yet — add a cloud first.".into());
    }
    if config_lock::is_encrypted(&path) != want_encrypted {
        return Err(if want_encrypted {
            "Your rclone config does not have a password.".into()
        } else {
            "Your rclone config already has a password.".into()
        });
    }
    Ok(path)
}

/// Put a password on the rclone config.
#[tauri::command]
async fn set_config_password(
    app: AppHandle,
    state: State<'_, EngineState>,
    password: String,
) -> Result<(), String> {
    if password.is_empty() {
        return Err("Choose a password for your rclone config.".into());
    }
    let path = config_for_change(&app, false)?;
    let exe =
        std::env::current_exe().map_err(|e| format!("Monti cannot find its own file: {e}"))?;
    let askpass = config_lock::askpass_command(&exe);
    run_encryption(
        &app,
        "set",
        &[
            ("RCLONE_PASSWORD_COMMAND", askpass.as_str()),
            (config_lock::ENV_NEW, password.as_str()),
        ],
    )?;
    if !config_lock::is_encrypted(&path) {
        return Err("rclone reported success, but the config is not encrypted.".into());
    }
    // The daemon read the config while it was still plain and cannot read it
    // again. Handing it the password beats restarting it: nothing that is
    // mounted has to notice this happened.
    {
        let mut eng = state.0.lock().unwrap();
        eng.config_pass = Some(password.clone());
    }
    unlock_daemon(&state, &password)?;
    // Never the password, and not even its length.
    log_line(&app, "a password was set on the rclone config");
    Ok(())
}

/// Change the password on the rclone config.
#[tauri::command]
async fn change_config_password(
    app: AppHandle,
    state: State<'_, EngineState>,
    current: String,
    password: String,
) -> Result<(), String> {
    if current.is_empty() {
        return Err("Enter the password your rclone config has now.".into());
    }
    if password.is_empty() {
        return Err("Choose the new password for your rclone config.".into());
    }
    config_for_change(&app, true)?;
    let exe =
        std::env::current_exe().map_err(|e| format!("Monti cannot find its own file: {e}"))?;
    let askpass = config_lock::askpass_command(&exe);
    // rclone runs the command twice for a change: once as it is, for the
    // password the file has, and once with RCLONE_PASSWORD_CHANGE=1 for the
    // one it is to get.
    run_encryption(
        &app,
        "set",
        &[
            ("RCLONE_PASSWORD_COMMAND", askpass.as_str()),
            (config_lock::ENV_OLD, current.as_str()),
            (config_lock::ENV_NEW, password.as_str()),
        ],
    )?;
    {
        let mut eng = state.0.lock().unwrap();
        eng.config_pass = Some(password.clone());
    }
    unlock_daemon(&state, &password)?;
    log_line(&app, "the rclone config password was changed");
    Ok(())
}

/// Take the password off the rclone config.
#[tauri::command]
async fn remove_config_password(
    app: AppHandle,
    state: State<'_, EngineState>,
    current: String,
) -> Result<(), String> {
    if current.is_empty() {
        return Err("Enter the password your rclone config has now.".into());
    }
    let path = config_for_change(&app, true)?;
    run_encryption(&app, "remove", &[("RCLONE_CONFIG_PASS", current.as_str())])?;
    if config_lock::is_encrypted(&path) {
        return Err("rclone reported success, but the config is still encrypted.".into());
    }
    // This is the one that cannot be done by talking to the daemon. A daemon
    // still holding the password writes it straight back: the next time
    // anything saves the config — a refreshed token is enough — the file is
    // encrypted again, with a password Monti has just been told to forget.
    // Measured on rclone 1.75, and `config/unlock` with an empty string does
    // not clear it. So this one costs a restart.
    {
        let mut eng = state.0.lock().unwrap();
        eng.config_pass = None;
    }
    if let Err(e) = restart_engine_preserving_mounts(&app, &state) {
        return Err(format!(
            "The password is off your config, but the engine did not restart, \
             and until it does it may write the password back: {e}"
        ));
    }
    log_line(&app, "the password was taken off the rclone config");
    Ok(())
}

/// Read-only proxy to rclone's RC API: credentials never leave the Rust
/// side, and only the endpoints the UI actually needs are reachable —
/// anything with side effects goes through a dedicated command above.
#[tauri::command]
async fn rc(state: State<'_, EngineState>, path: String, body: Value) -> Result<Value, String> {
    const ALLOWED: &[&str] = &["mount/listmounts", "core/stats", "vfs/stats"];
    if !ALLOWED.contains(&path.as_str()) {
        return Err(format!("rc path not allowed: {path}"));
    }
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    rc_raw(port, &pass, &path, &body)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct RemoteInfo {
    name: String,
    #[serde(rename = "type")]
    typ: String,
    has_own_key: bool,
    client_id: String,
    /// For drives mounted by Monti: whether the LIVE mount is read-only
    /// (the pref may have changed since it was mounted).
    mounted_read_only: Option<bool>,
    /// For an encrypted drive: where its files really live ("gdrive:Encrypted").
    /// A path, never a secret — and without it the card would not say which
    /// cloud is carrying the encrypted copy.
    wraps: Option<String>,
    /// When this drive was last signed in, straight out of monti.log
    /// ("2026-12-04 11:23:42", local time). The page counts the days off it.
    signed_in_at: Option<String>,
    /// When the sign-in is known to run out, and only when it is known.
    grant_ends: Option<String>,
}

/// When each drive was last signed in, keyed by remote name, read out of
/// monti.log. The log is where the answer already is — which means a drive
/// signed in long before this version is covered too, with nothing to
/// migrate. A rotated log simply answers nothing.
fn last_signins(app: &AppHandle) -> HashMap<String, String> {
    let Some(path) = app.path().app_data_dir().ok().map(|d| d.join("monti.log")) else {
        return HashMap::new();
    };
    let Ok(text) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    let mut out = HashMap::new();
    for line in text.lines() {
        if !line.is_char_boundary(19) {
            continue;
        }
        let (stamp, rest) = line.split_at(19);
        let rest = rest.trim_start();
        let name = rest
            .strip_prefix("auth flow finished (")
            .and_then(|r| r.strip_suffix(')'))
            .or_else(|| {
                rest.strip_prefix("new sign-in details for ")
                    .map(|r| r.trim_end_matches(':'))
            });
        if let Some(name) = name {
            out.insert(name.to_string(), stamp.to_string());
        }
    }
    out
}

/// The moment a sign-in is known to die — when it is known at all.
///
/// An access token comes with an hour. Google hands out a shorter one when
/// the grant behind it ends sooner, which is exactly what happens on the
/// last day of the seven that a key still in Testing gets: the token is
/// trimmed to end with the window. So a token holding well under an hour
/// is not a quirk, it is the end of the sign-in, to the second. Measured
/// on a real Testing key: 2564 seconds, landing on the consent plus seven
/// days to the second.
fn grant_ends(conf: &Value) -> Option<String> {
    let token: Value = serde_json::from_str(conf.get("token")?.as_str()?).ok()?;
    let ttl = token.get("expires_in")?.as_i64()?;
    if !(1..3000).contains(&ttl) {
        return None;
    }
    Some(token.get("expiry")?.as_str()?.to_string())
}

/// Sanitized view of the config for the UI: names, types and the public
/// half of the API key. Secrets (client_secret, tokens, passwords) never
/// reach the webview — the full config/dump stays on the Rust side.
#[tauri::command]
async fn list_remotes(
    app: AppHandle,
    state: State<'_, EngineState>,
) -> Result<Vec<RemoteInfo>, String> {
    let (port, pass, live_mounts) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone(), eng.mounts.clone())
    };
    let dump = rc_raw(port, &pass, "config/dump", &json!({}))?;
    // The log is only worth reading when some drive runs on the person's
    // own Google key: that is the only place the seven-day window exists.
    let own_key_drive = dump.as_object().is_some_and(|obj| {
        obj.values().any(|conf| {
            conf.get("type").and_then(Value::as_str) == Some("drive")
                && conf
                    .get("client_id")
                    .and_then(Value::as_str)
                    .is_some_and(|id| !id.trim().is_empty())
        })
    });
    let signins = if own_key_drive {
        last_signins(&app)
    } else {
        HashMap::new()
    };
    let mut out: Vec<RemoteInfo> =
        dump.as_object()
            .map(|obj| {
                obj.iter()
                    .map(|(name, conf)| {
                        let client_id = conf
                            .get("client_id")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .trim()
                            .to_string();
                        RemoteInfo {
                            name: name.clone(),
                            typ: conf
                                .get("type")
                                .and_then(Value::as_str)
                                .unwrap_or("?")
                                .to_string(),
                            has_own_key: !client_id.is_empty(),
                            client_id,
                            mounted_read_only: live_mounts.get(&format!("{name}:")).map(|m| {
                                m.vfs_opt
                                    .get("ReadOnly")
                                    .and_then(Value::as_bool)
                                    .unwrap_or(false)
                            }),
                            wraps: (conf.get("type").and_then(Value::as_str) == Some("crypt"))
                                .then(|| {
                                    conf.get("remote")
                                        .and_then(Value::as_str)
                                        .unwrap_or("")
                                        .to_string()
                                }),
                            signed_in_at: signins.get(name).cloned(),
                            grant_ends: grant_ends(conf),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

/// Drive rclone's interactive config state machine over the RC API
/// (config/create / config/update with opt.nonInteractive). Each step is
/// submitted `_async` so Cancel (job/stop) and a hard 5-minute deadline
/// work; for OAuth backends the daemon itself opens the browser and runs
/// the localhost callback server. Compared to the old CLI spawn this
/// needs no engine restart, keeps secrets out of argv and leaves the
/// config file with a single writer — the daemon.
///
/// Protocol notes (verified against rclone v1.74): every continue call
/// must repeat name/type/parameters; answers use Option.DefaultStr,
/// except config_is_local which we force to "true".
#[allow(clippy::too_many_arguments)]
fn config_state_machine(
    app: &AppHandle,
    port: u16,
    pass: &str,
    auth: &AuthState,
    endpoint: &str,
    name: &str,
    typ: Option<&str>,
    parameters: &Value,
    answers: &HashMap<&str, String>,
) -> Result<(), String> {
    let flow = NEXT_AUTH_FLOW.fetch_add(1, Ordering::Relaxed);
    {
        let mut slot = auth.0.lock().unwrap();
        if slot.is_some() {
            return Err("another authorization is already in progress".into());
        }
        *slot = Some(AuthClaim { flow, jobid: 0 }); // claimed, no job yet
    }
    log_line(app, &format!("auth flow started ({endpoint} {name})"));
    // Put the question in front of the person and wait for the answer. The
    // webview is the only one who can ask; if it is gone, there is no
    // choice to be made and the flow falls back to picking for itself.
    let ask = |choices: &[DriveChoice]| -> Option<String> {
        let pick = app.state::<PickState>();
        let (tx, rx) = std::sync::mpsc::channel();
        *pick.0.lock().unwrap() = Some(tx);
        let payload = json!({
            "drives": choices
                .iter()
                .map(|c| json!({ "value": c.value, "label": c.label }))
                .collect::<Vec<_>>()
        });
        if app.emit("pick-drive", payload).is_err() {
            *pick.0.lock().unwrap() = None;
            return None;
        }
        let answer = rx.recv_timeout(Duration::from_secs(240)).ok();
        *pick.0.lock().unwrap() = None;
        answer.filter(|v| !v.is_empty())
    };
    let result = drive_state_machine(
        port, pass, auth, flow, endpoint, name, typ, parameters, answers, &ask,
    );
    {
        // Only if the slot is still ours: a cancelled flow finishing late
        // must not take away the claim of the flow that replaced it.
        let mut slot = auth.0.lock().unwrap();
        if slot.map(|c| c.flow) == Some(flow) {
            *slot = None;
        }
    }
    match &result {
        Ok(()) => log_line(app, &format!("auth flow finished ({name})")),
        Err(e) => log_line(app, &format!("auth flow failed ({name}): {e}")),
    }
    result
}

#[allow(clippy::too_many_arguments)]
fn drive_state_machine(
    port: u16,
    pass: &str,
    auth: &AuthState,
    flow: u64,
    endpoint: &str,
    name: &str,
    typ: Option<&str>,
    parameters: &Value,
    // What to reply to a question rclone asks by name, when the default is
    // not the answer: Jottacloud asks which kind of sign-in this is and then
    // for a personal token, and neither can be guessed.
    answers: &HashMap<&str, String>,
    // How to put a choice in front of the person. Used only when a list of
    // drives has more than one entry worth showing; returns None if they
    // closed the question.
    ask: &dyn Fn(&[DriveChoice]) -> Option<String>,
) -> Result<(), String> {
    let mut deadline = std::time::Instant::now() + Duration::from_secs(300);
    // Drives already offered to rclone, so a second pass picks a new one.
    let mut tried: HashSet<String> = HashSet::new();
    // The last recoverable complaint, kept in case every drive fails.
    let mut last_error: Option<String> = None;
    let stop_job = |jobid: u64| {
        let _ = rc_raw(port, pass, "job/stop", &json!({ "jobid": jobid }));
    };
    let mut opt = json!({ "nonInteractive": true, "obscure": true });

    for _ in 0..60 {
        let mut body = json!({
            "name": name,
            "parameters": parameters,
            "opt": opt,
            "_async": true,
        });
        if let Some(t) = typ {
            body["type"] = t.into();
        }
        let jobid = rc_raw(port, pass, endpoint, &body)?["jobid"]
            .as_u64()
            .ok_or("daemon did not return a job id")?;
        {
            let mut slot = auth.0.lock().unwrap();
            if slot.map(|c| c.flow) != Some(flow) {
                stop_job(jobid);
                return Err("Authorization cancelled.".into());
            }
            *slot = Some(AuthClaim { flow, jobid });
        }

        // Poll this step; the OAuth step blocks here until the user
        // finishes in the browser.
        let output = loop {
            thread::sleep(Duration::from_millis(500));
            if auth.0.lock().unwrap().map(|c| c.flow) != Some(flow) {
                stop_job(jobid);
                return Err("Authorization cancelled.".into());
            }
            if std::time::Instant::now() > deadline {
                stop_job(jobid);
                return Err("Authorization timed out after 5 minutes.".into());
            }
            let status = rc_raw(port, pass, "job/status", &json!({ "jobid": jobid }))?;
            if status["finished"].as_bool() == Some(true) {
                if status["success"].as_bool() != Some(true) {
                    let e = status["error"].as_str().unwrap_or("authorization failed");
                    return Err(e.to_string());
                }
                break status["output"].clone();
            }
        };

        let step_err = output["Error"].as_str().unwrap_or("");
        let state = output["State"].as_str().unwrap_or("");
        if !step_err.is_empty() {
            // rclone answers a refused step with the error AND the state to
            // go back to — that is "that one did not work, choose another",
            // not the end of the road. Treating it as fatal is what made a
            // OneDrive account with a dud drive first in the list
            // unconnectable. With no state there is nowhere to go back to.
            if state.is_empty() {
                return Err(step_err.to_string());
            }
            last_error = Some(step_err.to_string());
            opt = json!({
                "nonInteractive": true,
                "obscure": true,
                "continue": true,
                "state": state,
                "result": "",
            });
            continue;
        }
        if state.is_empty() {
            return Ok(()); // machine done — token stored by the daemon
        }
        let option = &output["Option"];
        let asked = option["Name"].as_str().unwrap_or_default();
        let answer = if let Some(given) = answers.get(asked) {
            given.clone()
        } else if asked == "config_driveid" {
            let (named, plumbing) = rank_drives(&option["Examples"], &tried);
            let chosen = if named.len() > 1 && tried.is_empty() {
                // Several drives with real names: a work account with more
                // than one document library, where only the person knows
                // which one they mean.
                let asked_at = std::time::Instant::now();
                let answer = ask(&named);
                // Thinking time is theirs, not the flow's.
                deadline += asked_at.elapsed();
                match answer {
                    Some(v) => v,
                    None => return Err("Authorization cancelled.".into()),
                }
            } else if let Some(first) = named.first().or_else(|| plumbing.first()) {
                first.value.clone()
            } else {
                // Everything on offer has been tried and refused.
                return Err(last_error.unwrap_or_else(|| {
                    "Microsoft offered no drive that could be opened.".to_string()
                }));
            };
            tried.insert(chosen.clone());
            chosen
        } else if asked == "config_is_local" {
            "true".to_string() // we are the machine with the browser
        } else if let Some(s) = option["DefaultStr"].as_str() {
            s.to_string()
        } else {
            match &option["Default"] {
                Value::String(s) => s.clone(),
                Value::Null => String::new(),
                v => v.to_string(),
            }
        };
        opt = json!({
            "nonInteractive": true,
            "obscure": true,
            "continue": true,
            "state": state,
            "result": answer,
        });
    }
    Err("authorization did not finish (too many configuration steps)".into())
}

/// The fields a form may send, per provider. Anything else is dropped: the
/// webview must not be able to set arbitrary rclone options, and a name the
/// backend does not have would be stored and then quietly ignored.
///
/// `None` means Monti does not offer this provider. Adding one to the dialog
/// without adding it here is exactly the mistake a test below looks for.
fn allowed_params(provider: &str) -> Option<&'static [&'static str]> {
    Some(match provider {
        // An encrypted drive is a drive on top of another one. rclone stores
        // the password obscured (reversible, not encrypted) in its config, so
        // what this protects is the copy in the cloud — the dialog says so.
        "crypt" => &["remote", "password", "password2"],
        "webdav" => &["url", "vendor", "user", "pass"],
        "s3" => &[
            "provider",
            "access_key_id",
            "secret_access_key",
            "endpoint",
            "region",
        ],
        "b2" => &["account", "key"],
        // Storj takes either an access grant, which carries the encryption
        // passphrase inside it, or the three values one is made from.
        "storj" => &[
            "provider",
            "access_grant",
            "satellite_address",
            "api_key",
            "passphrase",
        ],
        // Koofr and Digi Storage know their own endpoint; "other" is the
        // one variant that has to be told where to connect.
        "koofr" => &["provider", "endpoint", "user", "password"],
        "mega" => &["user", "pass"],
        // Proton exchanges the one-time code for session tokens and writes
        // those itself; the form only ever sends these three.
        "protondrive" => &["username", "password", "2fa"],
        "sftp" => &["host", "port", "user", "pass", "key_file"],
        _ => return None,
    })
}

/// Where the webview delivers the answer to "which drive?". One flow asks
/// at a time, the same way one authorization runs at a time.
pub struct PickState(pub Mutex<Option<std::sync::mpsc::Sender<String>>>);

/// A drive as the person will see it: the id rclone wants, and the label
/// rclone built out of the drive's name and type.
#[derive(Clone, Debug)]
struct DriveChoice {
    value: String,
    label: String,
}

/// Microsoft hands back every drive an account has ever touched, and most
/// of them are plumbing: a metadata archive, a bundle container, drives
/// named after a bare GUID. On one real account five of the six were of
/// that kind, the sixth was the actual OneDrive — and the plumbing came
/// first, which is why picking the first drive failed. A person cannot
/// choose from such a list either, so Monti tells the two apart itself.
fn is_machine_made_name(label: &str) -> bool {
    // rclone's label is "Name (type)"; the type is its own, not the name's.
    let name = match label.rfind(" (") {
        Some(i) => &label[..i],
        None => label,
    }
    .trim();
    if name.is_empty() {
        return true;
    }
    if name == "ODCMetadataArchive" || name.starts_with("Bundles_") {
        return true;
    }
    let hex = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_hexdigit());
    // A bare GUID: 8-4-4-4-12.
    let parts: Vec<&str> = name.split('-').collect();
    if parts.len() == 5
        && [8, 4, 4, 4, 12]
            == [
                parts[0].len(),
                parts[1].len(),
                parts[2].len(),
                parts[3].len(),
                parts[4].len(),
            ]
        && parts.iter().all(|p| hex(p))
    {
        return true;
    }
    // A long run of hex with no word in it is an id, not a name.
    hex(name) && name.len() >= 16
}

/// Split the offered drives into the ones worth showing a person and the
/// rest, keeping rclone's order inside each group and dropping the ones
/// already tried.
fn rank_drives(examples: &Value, tried: &HashSet<String>) -> (Vec<DriveChoice>, Vec<DriveChoice>) {
    // One drive can be listed twice under different names: a real account
    // returned its OneDrive once as "Bundles_b896…" and once as "OneDrive",
    // the same id both times. Keep the name a person would recognize, or
    // the drive looks like plumbing and is tried last for nothing.
    let mut order: Vec<String> = Vec::new();
    let mut labels: HashMap<String, String> = HashMap::new();
    for item in examples.as_array().unwrap_or(&Vec::new()) {
        let value = item["Value"].as_str().unwrap_or("").to_string();
        if value.is_empty() || tried.contains(&value) {
            continue;
        }
        let label = item["Help"].as_str().unwrap_or("").to_string();
        match labels.get(&value) {
            None => {
                order.push(value.clone());
                labels.insert(value, label);
            }
            Some(kept) if is_machine_made_name(kept) && !is_machine_made_name(&label) => {
                labels.insert(value, label);
            }
            Some(_) => {}
        }
    }
    let mut named = Vec::new();
    let mut plumbing = Vec::new();
    for value in order {
        let label = labels.remove(&value).unwrap_or_default();
        let choice = DriveChoice {
            value,
            label: label.clone(),
        };
        if is_machine_made_name(&label) {
            plumbing.push(choice);
        } else {
            named.push(choice);
        }
    }
    (named, plumbing)
}

/// Providers whose sign-in is a browser round trip rather than a form.
const OAUTH_PROVIDERS: &[&str] = &["drive", "dropbox", "onedrive", "box", "pcloud", "yandex"];

/// Providers whose sign-in is neither a form nor a browser, but a short
/// dialog rclone runs: it asks, Monti answers from what the person typed.
const DIALOG_PROVIDERS: &[&str] = &["jottacloud"];

/// The webview's answer to "which drive?". An empty value means the
/// question was closed, which cancels the sign-in rather than guessing.
#[tauri::command]
async fn choose_drive(pick: State<'_, PickState>, value: String) -> Result<(), String> {
    let sender = pick.0.lock().unwrap().take();
    match sender {
        Some(tx) => {
            let _ = tx.send(value);
            Ok(())
        }
        None => Err("nothing is waiting for a drive to be chosen".into()),
    }
}

/// Of the fields a form provider takes, the ones that may be shown again:
/// an address, a user name, a key id. Never a password — everything left
/// out of this list comes back to the dialog blank, which for a secret is
/// the only right answer.
fn public_params(provider: &str) -> &'static [&'static str] {
    match provider {
        "webdav" => &["url", "vendor", "user"],
        // The access key id names the key; the secret access key is the key.
        "s3" => &["provider", "access_key_id", "endpoint", "region"],
        "b2" => &["account"],
        "storj" => &["provider", "satellite_address"],
        "koofr" => &["provider", "endpoint", "user"],
        "mega" => &["user"],
        "protondrive" => &["username"],
        "sftp" => &["host", "port", "user", "key_file"],
        _ => &[],
    }
}

/// Create a remote through the daemon's RC config API. For OAuth
/// providers the daemon opens the browser and runs the callback server;
/// optional client_id/client_secret let the user connect through their
/// own API key instead of rclone's shared one (retired during 2026).
/// No engine restart, no secrets in argv, single writer of the config.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn create_remote(
    app: AppHandle,
    state: State<'_, EngineState>,
    auth: State<'_, AuthState>,
    name: String,
    provider: String,
    client_id: Option<String>,
    client_secret: Option<String>,
    params: Option<HashMap<String, String>>,
) -> Result<(), String> {
    let ok_name = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !ok_name {
        return Err("remote name may contain only letters, digits, '-' and '_'".into());
    }
    // `config create` silently OVERWRITES an existing remote of the same
    // name — before OAuth even starts. Refuse: the user almost certainly
    // wants a second account, not to destroy the first one.
    {
        let eng = state.0.lock().unwrap();
        let dump = rc_raw(eng.port, &eng.pass, "config/dump", &json!({}))?;
        if dump.get(&name).is_some() {
            return Err(format!(
                "A drive named \"{name}\" already exists — pick another name, \
                 or remove the existing one first."
            ));
        }
    }
    // Jottacloud signs in through neither a form nor a browser: rclone asks
    // it in a short dialog — which kind of account, then a personal login
    // token from the account's security page, then which device to use. The
    // machinery that drives OAuth drives this too; it only needs to be told
    // what to answer, since neither reply can be guessed from a default.
    if DIALOG_PROVIDERS.contains(&provider.as_str()) {
        let token = params
            .as_ref()
            .and_then(|p| p.get("login_token"))
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .ok_or("a personal login token is required")?;
        let (port, pass) = {
            let eng = state.0.lock().unwrap();
            (eng.port, eng.pass.clone())
        };
        let answers = HashMap::from([
            ("config_type", "standard".to_string()),
            ("config_login_token", token),
        ]);
        if let Err(e) = config_state_machine(
            &app,
            port,
            &pass,
            &auth,
            "config/create",
            &name,
            Some(&provider),
            &json!({}),
            &answers,
        ) {
            // A token refused halfway leaves a section with no token in it.
            let _ = rc_raw(port, &pass, "config/delete", &json!({ "name": name }));
            return Err(engine::friendly_signin_error(&e, signin_hint(&provider)));
        }
        return verify_or_undo(port, &pass, &name, &provider);
    }

    let allowed_params: &[&str] = match provider.as_str() {
        p if OAUTH_PROVIDERS.contains(&p) => {
            let (port, pass) = {
                let eng = state.0.lock().unwrap();
                (eng.port, eng.pass.clone())
            };
            let mut parameters = serde_json::Map::new();
            if let Some(id) = client_id.filter(|s| !s.trim().is_empty()) {
                parameters.insert("client_id".into(), Value::String(id.trim().into()));
            }
            if let Some(secret) = client_secret.filter(|s| !s.trim().is_empty()) {
                parameters.insert("client_secret".into(), Value::String(secret.trim().into()));
            }
            if let Err(e) = config_state_machine(
                &app,
                port,
                &pass,
                &auth,
                "config/create",
                &name,
                Some(&provider),
                &Value::Object(parameters),
                &HashMap::new(),
            ) {
                // The section is written before OAuth finishes; an aborted
                // flow must not leave a broken token-less remote. The
                // duplicate-name guard above proved it did not exist.
                let _ = rc_raw(port, &pass, "config/delete", &json!({ "name": name }));
                return Err(e);
            }
            return Ok(());
        }
        p => allowed_params(p).ok_or_else(|| format!("unsupported provider: {p}"))?,
    };

    let mut parameters = serde_json::Map::new();
    for (key, value) in params.unwrap_or_default() {
        // A password is taken exactly as typed. Trimming one changes it
        // silently, and with an encrypted drive nobody would find out until
        // the files no longer open.
        let is_password = (provider == "crypt" && key.starts_with("password"))
            || (provider == "storj" && key == "passphrase");
        let value = if is_password {
            value
        } else {
            value.trim().to_string()
        };
        if value.is_empty() {
            continue;
        }
        if !allowed_params.contains(&key.as_str()) {
            return Err(format!("unexpected option: {key}"));
        }
        parameters.insert(key, Value::String(value));
    }
    if provider == "crypt" {
        // Without a password rclone would happily make a remote that
        // encrypts with an empty key — protection that is not protection.
        if !parameters.contains_key("password") {
            return Err("an encrypted drive needs a password".into());
        }
        let target = parameters
            .get("remote")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let base = target.split(':').next().unwrap_or_default();
        let eng = state.0.lock().unwrap();
        let dump = rc_raw(eng.port, &eng.pass, "config/dump", &json!({}))?;
        if base.is_empty() || dump.get(base).is_none() {
            return Err(format!(
                "\"{base}\" is not a drive on this computer — an encrypted \
                 drive is stored inside one you already have."
            ));
        }
    }
    if provider == "s3" {
        // Keys come from the form, never from env vars / IAM profiles.
        parameters.insert("env_auth".into(), Value::String("false".into()));
    }
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    write_section(port, &pass, &name, &provider, Value::Object(parameters))?;
    verify_or_undo(port, &pass, &name, &provider)
}

/// Write the drive into the config, and take it back out if writing it fails
/// halfway.
///
/// Some backends do real work while the section is being written: Storj
/// trades the satellite, key and passphrase for an access grant there and
/// then. When that is refused, rclone has already written what it was given
/// — so the drive appeared in the list under the error message saying it had
/// not been added, and was still there after a restart.
fn write_section(
    port: u16,
    pass: &str,
    name: &str,
    provider: &str,
    parameters: Value,
) -> Result<(), String> {
    let written = rc_raw(
        port,
        pass,
        "config/create",
        &json!({
            "name": name,
            "type": provider,
            "parameters": parameters,
            // obscure: store password fields rclone-obscured;
            // nonInteractive: never fall into a token/oauth prompt.
            "opt": { "obscure": true, "nonInteractive": true },
        }),
    );
    if let Err(e) = written {
        let _ = rc_raw(port, pass, "config/delete", &json!({ "name": name }));
        return Err(engine::friendly_signin_error(&e, signin_hint(provider)));
    }
    Ok(())
}

/// Providers whose sign-in can be proved on the spot, by asking for the
/// root listing right after the drive is written.
///
/// S3 is deliberately not here: keys are routinely scoped to one bucket,
/// and listing the root then fails for a key that is perfectly good.
/// Neither is crypt — the folder it encrypts into does not have to exist
/// yet, so "not found" is the normal answer for a new one.
const VERIFY_ON_CREATE: &[&str] = &[
    "b2",
    "jottacloud",
    "koofr",
    "mega",
    "protondrive",
    "sftp",
    "storj",
    "webdav",
];

/// The mistake each provider is usually refusing about, said before the
/// person starts checking fields that are fine. Every one of these is a
/// place where the right-looking value is the wrong one.
fn signin_hint(provider: &str) -> Option<&'static str> {
    match provider {
        "jottacloud" => Some(
            "Jottacloud wants a personal login token, made on the security \
             page of your account and good for one use.",
        ),
        "storj" => Some(
            "Storj takes an access grant or the API key from the console's \
             Access page — not the S3 credentials beside them. One that was \
             revoked there, or made in a project since deleted, is refused \
             exactly like a wrong one.",
        ),
        "koofr" => Some(
            "Koofr does not accept the password you sign in with: it wants \
             one made for apps, in Preferences → Password.",
        ),
        "b2" => Some(
            "Backblaze shows an application key once, when the key is made — \
             if it was not copied then, make a new key.",
        ),
        "mega" => Some(
            "MEGA has no app passwords, so an account with two-factor \
             authentication cannot be signed in to this way at all.",
        ),
        _ => None,
    }
}

/// Prove the credentials work before the drive is allowed to stay.
///
/// Writing a password into a config file does not check it: rclone signs in
/// the first time the drive is actually used, which is when somebody presses
/// Mount. A typo therefore became a drive in the list that looked fine and
/// failed minutes later, somewhere that could no longer say which field was
/// wrong — and for Proton it could not work at all, because a one-time code
/// is dead by then. So the sign-in happens here, while the form is still on
/// screen; if it is refused, the half-made drive goes away instead of waiting
/// in the list to fail later.
fn verify_or_undo(port: u16, pass: &str, name: &str, provider: &str) -> Result<(), String> {
    if !VERIFY_ON_CREATE.contains(&provider) {
        return Ok(());
    }
    if let Err(e) = rc_raw(
        port,
        pass,
        "operations/list",
        &json!({ "fs": fs_name_of(name)?, "remote": "" }),
    ) {
        let _ = rc_raw(port, pass, "config/delete", &json!({ "name": name }));
        return Err(engine::friendly_signin_error(&e, signin_hint(provider)));
    }
    if provider == "protondrive" {
        // The code is spent. Leaving it behind would make a session that
        // expires months from now fail as "incorrect credentials" instead of
        // saying the drive needs signing in again.
        let _ = rc_raw(
            port,
            pass,
            "config/update",
            &json!({
                "name": name,
                "parameters": { "2fa": "" },
                "opt": { "nonInteractive": true },
            }),
        );
    }
    Ok(())
}

/// Re-run the browser authorization for an existing remote — after the
/// user switches to their own API key, or when a token expires.
#[tauri::command]
async fn reconnect_remote(
    app: AppHandle,
    state: State<'_, EngineState>,
    auth: State<'_, AuthState>,
    name: String,
) -> Result<(), String> {
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    config_state_machine(
        &app,
        port,
        &pass,
        &auth,
        "config/update",
        &name,
        None,
        &json!({}),
        &HashMap::new(),
    )
}

/// Switch an existing remote to a different API key (client_id/secret) and
/// re-authorize in one browser trip. Empty values reset the remote back to
/// rclone's shared key.
#[tauri::command]
async fn update_remote_key(
    app: AppHandle,
    state: State<'_, EngineState>,
    auth: State<'_, AuthState>,
    name: String,
    client_id: String,
    client_secret: String,
) -> Result<(), String> {
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    config_state_machine(
        &app,
        port,
        &pass,
        &auth,
        "config/update",
        &name,
        None,
        &json!({
            "client_id": client_id.trim(),
            "client_secret": client_secret.trim(),
        }),
        &HashMap::new(),
    )
}

/// What the sign-in form should show when it is opened for a drive that
/// already exists: the provider, and the fields that are not secrets.
#[tauri::command]
async fn remote_credentials(state: State<'_, EngineState>, name: String) -> Result<Value, String> {
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    let dump = rc_raw(port, &pass, "config/dump", &json!({}))?;
    let section = dump
        .get(&name)
        .ok_or_else(|| format!("there is no drive called \"{name}\""))?;
    let provider = section["type"].as_str().unwrap_or_default().to_string();
    let mut fields = serde_json::Map::new();
    for key in public_params(&provider) {
        if let Some(value) = section.get(*key).and_then(Value::as_str) {
            fields.insert((*key).into(), Value::String(value.into()));
        }
    }
    Ok(json!({ "type": provider, "fields": fields }))
}

/// Write new sign-in details for a drive that already exists, keeping the
/// drive itself — its name, mount folder, hidden folders and cache stay.
///
/// Verified before it is kept. A password is typed blind, and a drive whose
/// details were replaced by a typo would be a working drive turned broken,
/// so the provider is asked to answer with them first and the old details go
/// back if it refuses. Fields left blank are left alone: a form that shows
/// an empty password box must not read that as "the password is now empty".
fn apply_credentials(
    port: u16,
    pass: &str,
    name: &str,
    params: HashMap<String, String>,
) -> Result<(), String> {
    let dump = rc_raw(port, pass, "config/dump", &json!({}))?;
    let section = dump
        .get(name)
        .ok_or_else(|| format!("there is no drive called \"{name}\""))?;
    let provider = section["type"].as_str().unwrap_or_default().to_string();
    if OAUTH_PROVIDERS.contains(&provider.as_str()) {
        return Err("this drive signs in through the browser — use Re-authorize".into());
    }
    if provider == "crypt" {
        // Not a sign-in at all: the password is the key. A new one does not
        // unlock what the old one locked, it just stops the files opening.
        return Err(
            "an encrypted drive's password cannot be changed: everything \
                    already stored in it was encrypted with the old one."
                .into(),
        );
    }
    let allowed =
        allowed_params(&provider).ok_or_else(|| format!("unsupported provider: {provider}"))?;

    let mut parameters = serde_json::Map::new();
    for (key, value) in params {
        let value = value.trim().to_string();
        if value.is_empty() {
            continue;
        }
        if !allowed.contains(&key.as_str()) {
            return Err(format!("unexpected option: {key}"));
        }
        parameters.insert(key, Value::String(value));
    }
    if parameters.is_empty() {
        return Err("nothing to change — fill in what should be different".into());
    }

    // What goes back if the new details are refused. Passwords come out of
    // the config already obscured, so they are put back untouched: obscuring
    // an obscured password produces a third, wrong password.
    let previous: serde_json::Map<String, Value> = parameters
        .keys()
        .map(|key| {
            (
                key.clone(),
                section
                    .get(key)
                    .cloned()
                    .unwrap_or_else(|| Value::String(String::new())),
            )
        })
        .collect();
    let restore = |port: u16, pass: &str| {
        let _ = rc_raw(
            port,
            pass,
            "config/update",
            &json!({
                "name": name,
                "parameters": previous,
                "opt": { "noObscure": true, "nonInteractive": true },
            }),
        );
    };

    rc_raw(
        port,
        pass,
        "config/update",
        &json!({
            "name": name,
            "parameters": parameters,
            "opt": { "obscure": true, "nonInteractive": true },
        }),
    )?;

    if let Err(e) = rc_raw(
        port,
        pass,
        "operations/list",
        &json!({ "fs": fs_name_of(name)?, "remote": "" }),
    ) {
        restore(port, pass);
        return Err(engine::friendly_signin_error(&e, signin_hint(&provider)));
    }
    if provider == "protondrive" {
        // Spent the moment the sign-in above went through, exactly as at
        // creation; leaving it behind breaks the next session instead.
        let _ = rc_raw(
            port,
            pass,
            "config/update",
            &json!({
                "name": name,
                "parameters": { "2fa": "" },
                "opt": { "nonInteractive": true },
            }),
        );
    }
    Ok(())
}

/// New sign-in details for a form-based drive, and a fresh mount if the
/// drive was mounted with the old ones.
#[tauri::command]
async fn update_remote_credentials(
    app: AppHandle,
    state: State<'_, EngineState>,
    auth: State<'_, AuthState>,
    name: String,
    params: HashMap<String, String>,
) -> Result<(), String> {
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    // Jottacloud is signed in again the way it was signed in: by running
    // rclone's dialog with a fresh token, not by writing a field. The old
    // section goes back if the new token is refused, exactly as a refused
    // password does — half a sign-in is worse than the expired one.
    if params.contains_key("login_token") {
        let token = params["login_token"].trim().to_string();
        if token.is_empty() {
            return Err("a personal login token is required".into());
        }
        let dump = rc_raw(port, &pass, "config/dump", &json!({}))?;
        let previous = dump
            .get(&name)
            .and_then(Value::as_object)
            .cloned()
            .ok_or_else(|| format!("there is no drive called \"{name}\""))?;
        let restore = || {
            let _ = rc_raw(
                port,
                &pass,
                "config/update",
                &json!({
                    "name": name,
                    "parameters": previous,
                    "opt": { "noObscure": true, "nonInteractive": true },
                }),
            );
        };
        let answers = HashMap::from([
            ("config_type", "standard".to_string()),
            ("config_login_token", token),
        ]);
        let done = config_state_machine(
            &app,
            port,
            &pass,
            &auth,
            "config/update",
            &name,
            Some("jottacloud"),
            &json!({}),
            &answers,
        )
        .and_then(|()| {
            rc_raw(
                port,
                &pass,
                "operations/list",
                &json!({ "fs": fs_name_of(&name)?, "remote": "" }),
            )
            .map(|_| ())
        });
        if let Err(e) = done {
            restore();
            return Err(engine::friendly_signin_error(&e, signin_hint("jottacloud")));
        }
    } else {
        apply_credentials(port, &pass, &name, params)?;
    }
    log_line(&app, &format!("new sign-in details for {name}:"));

    // rclone builds a drive once, when it is mounted, and keeps using what
    // it was built with. A mount made with the details that stopped working
    // would go on failing until the next restart, which reads as "the fix
    // did nothing" — so it is made again here.
    let fs_name = fs_name_of(&name)?;
    let entry = {
        let eng = state.0.lock().unwrap();
        eng.mounts.get(&fs_name).cloned()
    };
    if let Some(entry) = entry {
        let _ = rc_raw(
            port,
            &pass,
            "mount/unmount",
            &json!({ "mountPoint": entry.mount_point }),
        );
        engine::mount_guarded(port, &pass, &fs_name, &entry)?;
        log_line(&app, &format!("remounted {fs_name} with the new details"));
    }
    Ok(())
}

/// Abort an in-flight browser authorization (Cancel button): empty the
/// slot — the polling loop notices and stops the daemon-side job.
#[tauri::command]
async fn cancel_create_remote(
    state: State<'_, EngineState>,
    auth: State<'_, AuthState>,
) -> Result<(), String> {
    let jobid = auth.0.lock().unwrap().take().map(|c| c.jobid);
    if let Some(jobid) = jobid.filter(|&j| j > 0) {
        let (port, pass) = {
            let eng = state.0.lock().unwrap();
            (eng.port, eng.pass.clone())
        };
        // Off the main thread: job/stop is an RC call with the 120-second
        // default timeout, and Cancel must never be the click that freezes
        // the window it belongs to.
        let _ = rc_raw(port, &pass, "job/stop", &json!({ "jobid": jobid }));
    }
    Ok(())
}

/// Delete a remote from the rclone config. Done through the RC API, which
/// updates both the daemon's memory and the config file — no engine
/// restart, so other mounted drives are untouched.
#[tauri::command]
async fn delete_remote(
    app: AppHandle,
    state: State<'_, EngineState>,
    name: String,
    mount_point: Option<String>,
) -> Result<(), String> {
    // Deleting the config of a mounted remote would strand the mount
    // (and a systemd-managed one would break on its next restart).
    if let Some(m) = read_proc_mounts().into_iter().find(|m| m.remote == name) {
        return Err(format!(
            "\"{name}\" is mounted at {} — unmount it first.",
            m.mount_point
        ));
    }
    {
        let eng = state.0.lock().unwrap();
        rc_raw(
            eng.port,
            &eng.pass,
            "config/delete",
            &json!({ "name": name }),
        )?;
    }
    // Leave no trace: drop the now-unused mount folder(s). remove_dir
    // refuses non-empty directories, so user files are never at risk.
    let home = app.path().home_dir().map_err(|e| e.to_string())?;
    let clouddrives = home.join("CloudDrives");
    if !name.is_empty() && !name.contains('/') && !name.contains('\\') && !name.starts_with('.') {
        let _ = fs::remove_dir(clouddrives.join(&name));
    }
    if let Some(custom) = mount_point
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    {
        let p = match custom.strip_prefix("~/") {
            Some(rest) => home.join(rest),
            None => PathBuf::from(custom),
        };
        // Only tidy inside the user's home, and never the home dir itself.
        // starts_with compares components, so "~/../../var/tmp/x" passes it
        // while pointing outside — a path with a ".." in it is refused
        // outright rather than reasoned about.
        let climbs = p
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir));
        if !climbs && p.starts_with(&home) && p != home {
            let _ = fs::remove_dir(&p);
        }
    }
    let _ = fs::remove_dir(&clouddrives); // gone too once the last drive leaves
                                          // A "mount at login" service for a drive that no longer exists is a
                                          // failure at every login from now on, and nothing on screen would ever
                                          // mention it again — the card it belonged to is gone.
    if let Ok(status) = boot_status_of(&app, &name) {
        if status.installed {
            let _ = systemctl(&["disable", "--now", &status.unit_name]);
            let _ = fs::remove_file(&status.path);
            let _ = systemctl(&["daemon-reload"]);
            log_line(
                &app,
                &format!("removed {} with the drive", status.unit_name),
            );
        }
    }
    log_line(&app, &format!("deleted remote {name}"));
    Ok(())
}

/// Turn a drive name into the fs string rclone expects, refusing anything
/// that is not a plain name.
///
/// Only `create_remote` checked its argument; everywhere else the name
/// arrived from the interface and went straight into `format!("{name}:")`.
/// rclone reads far more than a name there: `:local:` or
/// `:alias,remote=/etc:` are on-the-fly connection strings that select a
/// backend of their own, which turns "unmount this drive" or "clear this
/// drive's cache" into an instruction about somewhere else entirely.
///
/// The rule is deliberately looser than the one for new drives: a config
/// written by hand may hold names with dots or spaces in them, and refusing
/// to work with those would break people who never used the dialog. What is
/// refused is the punctuation that makes a connection string.
fn fs_name_of(name: &str) -> Result<String, String> {
    let bad = name.is_empty()
        || name.starts_with('-')
        || name.starts_with('.')
        || name
            .chars()
            .any(|c| matches!(c, ':' | ',' | '/' | '\\') || c.is_control());
    if bad {
        return Err(format!("not a drive name: {name:?}"));
    }
    Ok(format!("{name}:"))
}

/// rclone's local VFS cache for one remote: vfs/<name> holds file copies,
/// vfsMeta/<name> their metadata.
fn vfs_cache_dirs(app: &AppHandle, name: &str) -> Result<Vec<PathBuf>, String> {
    // The name lands in a filesystem path — refuse anything that could
    // escape the cache root. rclone itself forbids '/' in remote names.
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.starts_with('.') {
        return Err(format!("invalid remote name: {name:?}"));
    }
    let cache = app.path().cache_dir().map_err(|e| e.to_string())?; // ~/.cache
    let root = cache.join("rclone");
    Ok(vec![
        root.join("vfs").join(name),
        root.join("vfsMeta").join(name),
    ])
}

/// Where rclone actually keeps this drive's cache, asked of rclone itself.
///
/// The guess above — vfs/<name> — is right for the drives Monti creates and
/// wrong for others: an alias remote is filed under the backend it wraps
/// (vfs/local/<path>), so the settings dialog reported an empty cache while
/// gigabytes sat on the disk, and "Clear cache" cleared nothing. A mounted
/// drive can be asked; an unmounted one has no VFS to ask, and there the
/// guess is all there is.
fn vfs_cache_dirs_live(port: u16, pass: &str, fs_name: &str) -> Option<Vec<PathBuf>> {
    let stats =
        engine::rc_raw_with_timeout(port, pass, "vfs/stats", &json!({ "fs": fs_name }), 5).ok()?;
    let disk = stats.get("diskCache")?;
    let one = |key: &str| disk.get(key).and_then(Value::as_str).map(PathBuf::from);
    let dirs: Vec<PathBuf> = [one("path"), one("pathMeta")]
        .into_iter()
        .flatten()
        .collect();
    (!dirs.is_empty()).then_some(dirs)
}

fn dir_size(path: &std::path::Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    entries
        .flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => dir_size(&e.path()),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

/// What the provider says about space on one remote.
///
/// Every field is optional on purpose: backends disagree about what they
/// can answer — Drive reports all of it, S3 nothing — and a number nobody
/// knows must be shown as absent, not as zero.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AboutInfo {
    total: Option<u64>,
    used: Option<u64>,
    free: Option<u64>,
    trashed: Option<u64>,
}

/// Whether a mounted drive still answers the provider behind it.
///
/// Mounting proves less than it looks. WebDAV mounts without ever sending
/// the password; a drive whose keys were withdrawn stays mounted, green and
/// empty, and rclone reports every refusal into its own log — where nobody
/// is looking. One `stat` of the root settles it, and the answer comes back
/// through the same explaining path as any other failure, mark and all.
#[tauri::command]
async fn drive_reachable(state: State<'_, EngineState>, name: String) -> Result<(), String> {
    let fs_name = fs_name_of(&name)?;
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    engine::rc_raw_with_timeout(
        port,
        &pass,
        "operations/stat",
        &json!({ "fs": fs_name, "remote": "" }),
        15,
    )?;
    Ok(())
}

/// What a drive is told when its backend has no quota to report. The window
/// treats any failure here as "this provider does not answer that", so the
/// words only ever reach a log.
const NO_ABOUT: &str = "this backend does not report a quota";

/// Space used in the cloud, so nobody has to open a web interface to find
/// out whether their Drive is full.
///
/// This one call goes to the provider, so it gets a timeout of its own: a
/// slow or unreachable backend must leave the drive card usable rather
/// than hold up the whole list.
#[tauri::command]
async fn remote_about(state: State<'_, EngineState>, name: String) -> Result<AboutInfo, String> {
    let fs_name = fs_name_of(&name)?;
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        // Asked once. A backend that cannot answer never starts being able
        // to, and every asking is an ERROR line in the engine log.
        if eng.no_about.contains(&name) {
            return Err(NO_ABOUT.into());
        }
        (eng.port, eng.pass.clone())
    };
    let v = match engine::rc_raw_with_timeout(
        port,
        &pass,
        "operations/about",
        &json!({ "fs": fs_name }),
        20,
    ) {
        Ok(v) => v,
        Err(e) => {
            if e.to_lowercase().contains("support about") {
                state.0.lock().unwrap().no_about.insert(name);
            }
            return Err(e);
        }
    };
    let num = |key: &str| v.get(key).and_then(Value::as_u64);
    Ok(AboutInfo {
        total: num("total"),
        used: num("used"),
        free: num("free"),
        trashed: num("trashed"),
    })
}

/// One file saved into a mounted drive that has not reached the cloud yet.
///
/// The VFS keeps these in a queue of its own: a file is written to the disk
/// cache at once, so the application that saved it is free immediately, and
/// the upload happens afterwards — on a train, or with the Wi-Fi gone, it
/// waits, and retries with a growing delay. Until now Monti knew only how
/// many there were, which is enough to refuse an unmount and nothing else.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Waiting {
    id: u64,
    /// Path inside the drive, as the VFS holds it.
    name: String,
    size: u64,
    /// Seconds until the next attempt; negative means it is due already.
    expiry: f64,
    tries: u64,
    uploading: bool,
}

/// What a drive still owes the cloud, soonest first.
#[tauri::command(async)]
async fn outbox(state: State<'_, EngineState>, name: String) -> Result<Vec<Waiting>, String> {
    let fs_name = fs_name_of(&name)?;
    let (port, pass, mounted) = {
        let eng = state.0.lock().unwrap();
        (
            eng.port,
            eng.pass.clone(),
            eng.mounts.contains_key(&fs_name),
        )
    };
    // An unmounted drive has no VFS, and asking anyway makes rclone write an
    // error to its log for every drawing of the list.
    if !mounted {
        return Ok(Vec::new());
    }
    let v = engine::rc_raw_with_timeout(port, &pass, "vfs/queue", &json!({ "fs": fs_name }), 5)?;
    let mut out: Vec<Waiting> = v
        .get("queue")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|i| {
                    Some(Waiting {
                        id: i.get("id").and_then(Value::as_u64)?,
                        name: i.get("name").and_then(Value::as_str)?.to_string(),
                        size: i.get("size").and_then(Value::as_u64).unwrap_or(0),
                        expiry: i.get("expiry").and_then(Value::as_f64).unwrap_or(0.0),
                        tries: i.get("tries").and_then(Value::as_u64).unwrap_or(0),
                        uploading: i.get("uploading").and_then(Value::as_bool).unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    // The order rclone transfers them in: lowest expiry first, and the ones
    // already moving at the top of that.
    out.sort_by(|a, b| {
        b.uploading
            .cmp(&a.uploading)
            .then(a.expiry.total_cmp(&b.expiry))
    });
    Ok(out)
}

/// Stop waiting and try this file now — or every file in the queue when no
/// id is given.
///
/// rclone's own way of saying "now" is a large negative expiry, and an item
/// already uploading ignores it, which is the right thing: interrupting a
/// transfer to start it again would lose the part that is already up.
#[tauri::command(async)]
async fn outbox_send_now(
    app: AppHandle,
    state: State<'_, EngineState>,
    name: String,
    id: Option<u64>,
) -> Result<(), String> {
    let fs_name = fs_name_of(&name)?;
    let (port, pass, mounted) = {
        let eng = state.0.lock().unwrap();
        (
            eng.port,
            eng.pass.clone(),
            eng.mounts.contains_key(&fs_name),
        )
    };
    if !mounted {
        return Err(format!("\"{name}\" is not mounted"));
    }
    let ids: Vec<u64> = match id {
        Some(one) => vec![one],
        None => outbox(state.clone(), name.clone())
            .await?
            .iter()
            .filter(|w| !w.uploading)
            .map(|w| w.id)
            .collect(),
    };
    for id in &ids {
        let hurried = engine::rc_raw_with_timeout(
            port,
            &pass,
            "vfs/queue-set-expiry",
            &json!({ "fs": fs_name, "id": id, "expiry": -1_000_000_000.0 }),
            5,
        );
        // A file can leave the queue between the list being drawn and the
        // button being pressed — it went up by itself, which is what the
        // press was asking for. rclone answers "id not found"; the person
        // got what they wanted, so this is not news to put on screen.
        if hurried.is_err()
            && outbox(state.clone(), name.clone())
                .await?
                .iter()
                .any(|w| w.id == *id)
        {
            hurried?;
        }
    }
    log_line(
        &app,
        &format!("asked {name} to send {} waiting file(s) now", ids.len()),
    );
    Ok(())
}

/// Bytes of cached file copies a remote keeps under ~/.cache/rclone.
#[tauri::command(async)]
async fn vfs_cache_size(
    app: AppHandle,
    state: State<'_, EngineState>,
    name: String,
) -> Result<u64, String> {
    let fs_name = fs_name_of(&name)?;
    let (port, pass, mounted) = {
        let eng = state.0.lock().unwrap();
        (
            eng.port,
            eng.pass.clone(),
            eng.mounts.contains_key(&fs_name),
        )
    };
    // Only a mounted drive has a VFS to ask. Asking anyway is not free: the
    // answer is "no VFS found", which rclone writes to the engine log as an
    // ERROR — once per unmounted drive, every time the list is drawn.
    let dirs = mounted
        .then(|| vfs_cache_dirs_live(port, &pass, &fs_name))
        .flatten()
        .map_or_else(|| vfs_cache_dirs(&app, &name), Ok)?;
    Ok(dirs.iter().map(|d| dir_size(d)).sum())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CacheInfo {
    /// Bytes cached by all drives together.
    used: u64,
    /// Free space left on the disk that holds the cache.
    free: u64,
    /// Limit a drive gets when the user has not chosen one.
    default_limit: String,
}

/// The engine's list of finished transfers, newest first.
///
/// Answers "is this thing actually doing anything?" — the question behind
/// most "my mount is broken" reports, where the real answer is usually
/// "yes, it uploaded that file an hour ago".
///
/// The list lives in the daemon and starts empty after every restart; it
/// is a session log, not a history, and the interface says so.
#[tauri::command]
async fn transfer_history(state: State<'_, EngineState>) -> Result<Value, String> {
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    engine::rc_raw_with_timeout(port, &pass, "core/transferred", &json!({}), 5)
}

/// Read or set the engine's transfer speed limit.
///
/// `rate` is an rclone bandwidth string ("1M", "500k", "off") or None to
/// only ask. The limit applies to the whole engine and takes effect at
/// once, which is the point: someone throttles Monti because an upload is
/// making a video call stutter *now*.
#[tauri::command]
async fn bandwidth_limit(
    state: State<'_, EngineState>,
    rate: Option<String>,
) -> Result<String, String> {
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    let body = match &rate {
        Some(r) => json!({ "rate": r }),
        None => json!({}),
    };
    let v = engine::rc_raw_with_timeout(port, &pass, "core/bwlimit", &body, 5)?;
    // rclone answers with "rate" ("off" or e.g. "1M"); older builds only
    // send the byte counts, so fall back to those rather than show nothing.
    Ok(v.get("rate")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| match v.get("bytesPerSecond").and_then(Value::as_i64) {
            Some(n) if n <= 0 => "off".into(),
            Some(n) => format!("{n}"),
            None => "off".into(),
        }))
}

/// Put a message on the desktop for something the person must not miss —
/// the engine dying, the disk filling up.
///
/// Linux notifications go through a D-Bus service that only exists if a
/// notification daemon is running: standard on KDE, GNOME, XFCE and the
/// rest, absent on a bare window manager without dunst or mako. A missing
/// daemon must be as harmless as a missing tray icon, so failure is logged
/// and swallowed — the same event is always on screen inside the app too.
#[tauri::command(async)]
fn notify_user(app: AppHandle, title: String, body: String) {
    // Showing a notification is a D-Bus round trip; on a session bus with no
    // daemon it fails, and either way it has no business blocking a command.
    std::thread::spawn(move || {
        let sent = notify_rust::Notification::new()
            .appname("Monti")
            .summary(&title)
            .body(&body)
            .icon("monti")
            .show();
        if let Err(e) = sent {
            log_line(&app, &format!("desktop notification unavailable: {e}"));
        }
    });
}

/// Free space on the disk holding the cache — one statvfs, no directory
/// walk, so the drives screen can ask for it every time it redraws.
#[tauri::command(async)]
fn disk_free(app: AppHandle) -> Result<u64, String> {
    let root = app
        .path()
        .cache_dir()
        .map_err(|e| e.to_string())?
        .join("rclone");
    Ok(engine::free_space(&root)
        .or_else(|| engine::free_space(std::path::Path::new("/")))
        .unwrap_or(0))
}

/// Cache totals for the Settings screen and the low-disk warning.
#[tauri::command(async)]
fn cache_info(app: AppHandle) -> Result<CacheInfo, String> {
    let root = app
        .path()
        .cache_dir()
        .map_err(|e| e.to_string())?
        .join("rclone");
    Ok(CacheInfo {
        used: dir_size(&root.join("vfs")) + dir_size(&root.join("vfsMeta")),
        free: engine::free_space(&root)
            .or_else(|| engine::free_space(std::path::Path::new("/")))
            .unwrap_or(0),
        default_limit: engine::default_cache_max_size(&root),
    })
}

/// Delete a remote's local VFS cache. Cloud data is not touched.
///
/// Refuses while the remote is mounted: rclone keeps open handles into
/// these files, and pulling them out from under a live mount can fail
/// reads and drop writes that were still queued for upload.
#[tauri::command(async)]
fn clear_vfs_cache(app: AppHandle, name: String) -> Result<(), String> {
    if let Some(m) = read_proc_mounts().into_iter().find(|m| m.remote == name) {
        return Err(format!(
            "\"{name}\" is mounted at {} — unmount it before clearing the cache.",
            m.mount_point
        ));
    }
    // Only the guess is available here: clearing is refused while the drive
    // is mounted, and an unmounted drive has no VFS to ask where its cache
    // went. For the drives Monti creates the guess is right; a hand-made
    // alias remote files its cache under the backend it wraps, and there is
    // nothing on the machine that still knows the mapping.
    for dir in vfs_cache_dirs(&app, &name)? {
        if dir.is_dir() {
            fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
        }
    }
    log_line(&app, &format!("cleared vfs cache of {name}"));
    Ok(())
}

/// Whether this drive's provider can hand out a link to a file. Google
/// Drive, Dropbox, OneDrive and pCloud can; S3, SFTP and WebDAV cannot, and
/// a button that fails for half the drives is worse than no button.
#[tauri::command]
async fn supports_links(state: State<'_, EngineState>, name: String) -> Result<bool, String> {
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    let info = engine::rc_raw_with_timeout(
        port,
        &pass,
        "operations/fsinfo",
        &json!({ "fs": fs_name_of(&name)? }),
        20,
    )?;
    Ok(info
        .get("Features")
        .and_then(|f| f.get("PublicLink"))
        .and_then(Value::as_bool)
        .unwrap_or(false))
}

/// Pick a file inside a mounted drive and ask the provider for a link to it.
///
/// The file chooser starts in the drive's own folder, so what comes back is
/// a path Monti can turn into the remote path the provider expects.
/// Returns None when the chooser was dismissed.
#[tauri::command]
async fn share_link(state: State<'_, EngineState>, name: String) -> Result<Option<String>, String> {
    let (port, pass, mount_point) = {
        let eng = state.0.lock().unwrap();
        let point = eng
            .mounts
            .get(&format!("{name}:"))
            .map(|m| PathBuf::from(&m.mount_point))
            .ok_or("mount the drive first — links are made from its files")?;
        (eng.port, eng.pass.clone(), point)
    };
    let Some(file) = rfd::FileDialog::new()
        .set_title("Pick a file to share")
        .set_directory(&mount_point)
        .pick_file()
    else {
        return Ok(None);
    };
    let remote = file
        .strip_prefix(&mount_point)
        .map_err(|_| {
            format!(
                "pick a file inside {} — that folder is the drive",
                mount_point.display()
            )
        })?
        .to_string_lossy()
        .into_owned();
    let out = engine::rc_raw_with_timeout(
        port,
        &pass,
        "operations/publiclink",
        &json!({ "fs": fs_name_of(&name)?, "remote": remote }),
        60,
    )?;
    out.get("url")
        .and_then(Value::as_str)
        .map(|u| Some(u.to_string()))
        .ok_or_else(|| "the provider returned no link".into())
}

/// Ask for a folder with the system's own chooser.
///
/// Typing a path is fine until it is not: a typo in a mount folder shows up
/// as a mount that fails for no visible reason.
///
/// The dialog must NOT be opened from the main thread. rfd's GTK backend
/// runs it on a GTK thread of its own and blocks the caller until it closes,
/// so asking the main thread to do that deadlocks the whole app — measured,
/// with the main thread parked in a futex and the window frozen. Commands
/// declared `async` run off the main thread, which is exactly what is wanted.
#[tauri::command]
async fn pick_folder(app: AppHandle, start: Option<String>) -> Result<Option<String>, String> {
    let home = app.path().home_dir().ok();
    let mut dialog = rfd::FileDialog::new().set_title("Choose a folder");
    // Start where the person already is, or at home — never at "/".
    let start_dir = start
        .map(|s| match s.strip_prefix("~/") {
            Some(rest) => home.clone().map(|h| h.join(rest)).unwrap_or(rest.into()),
            None => PathBuf::from(s),
        })
        .filter(|p| p.is_dir())
        .or(home);
    if let Some(dir) = start_dir {
        dialog = dialog.set_directory(dir);
    }
    Ok(dialog.pick_folder().map(|p| p.display().to_string()))
}

/// Choose one file. Used for an SSH key, which is why it starts in ~/.ssh
/// and offers what is in there first: a key is picked once, by somebody who
/// knows its name and not its path.
///
/// Same thread rule as `pick_folder`: `async`, so rfd's GTK dialog does not
/// run on the main thread and freeze the window it belongs to.
#[tauri::command(async)]
async fn pick_file(app: AppHandle, start: Option<String>) -> Result<Option<String>, String> {
    let home = app.path().home_dir().ok();
    let mut dialog = rfd::FileDialog::new().set_title("Choose a file");
    let start_dir = start
        .map(|s| match s.strip_prefix("~/") {
            Some(rest) => home.clone().map(|h| h.join(rest)).unwrap_or(rest.into()),
            None => PathBuf::from(s),
        })
        .and_then(|p| {
            if p.is_dir() {
                Some(p)
            } else {
                p.parent().filter(|d| d.is_dir()).map(PathBuf::from)
            }
        })
        .or_else(|| home.as_ref().map(|h| h.join(".ssh")).filter(|p| p.is_dir()))
        .or(home);
    if let Some(dir) = start_dir {
        dialog = dialog.set_directory(dir);
    }
    Ok(dialog.pick_file().map(|p| p.display().to_string()))
}

/// The private keys sitting in ~/.ssh, newest first, so the SFTP form can
/// offer them instead of asking for a path. A public key is not one, and
/// neither is config, known_hosts or an agent socket.
#[tauri::command]
fn ssh_keys(app: AppHandle) -> Vec<String> {
    let Ok(home) = app.path().home_dir() else {
        return Vec::new();
    };
    let dir = home.join(".ssh");
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut keys: Vec<(std::time::SystemTime, String)> = entries
        .filter_map(Result::ok)
        .filter(|e| e.path().is_file())
        .filter(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy();
            !name.ends_with(".pub")
                && !matches!(
                    name.as_ref(),
                    "config" | "known_hosts" | "known_hosts.old" | "authorized_keys"
                )
        })
        // A key starts with a PEM header. Reading the first line keeps
        // everything else in that folder out of a list of keys — and the
        // file's contents never leave this function.
        .filter(|e| {
            fs::read(e.path())
                .ok()
                .map(|bytes| bytes.starts_with(b"-----BEGIN "))
                .unwrap_or(false)
        })
        .map(|e| {
            let when = e
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            (when, e.path().display().to_string())
        })
        .collect();
    keys.sort_by_key(|k| std::cmp::Reverse(k.0));
    keys.into_iter().map(|(_, path)| path).collect()
}

/// The drives Monti itself mounted: drive name → folder.
///
/// The interface cannot get this from rclone's own listing. `mount/listmounts`
/// answers with the canonical fs, and that is "gdrive:" for a cloud, "name:."
/// for a local remote and a bare filesystem path for an alias — the last of
/// which carries no drive name at all, so the card said "not mounted" while
/// the folder was mounted and full. Monti's own record always knows.
#[tauri::command]
/// `async` on purpose, like every other command that touches the engine
/// mutex. A plain command runs inline on the main thread, and this one waits
/// on the same lock a restart holds for the whole stop-start-remount — up to
/// two minutes per unreachable drive. The window would stop repainting, the
/// tray would stop opening, and Close would do nothing, all while the drives
/// came back perfectly well underneath.
async fn own_mounts(state: State<'_, EngineState>) -> Result<HashMap<String, String>, String> {
    let eng = state.0.lock().unwrap();
    Ok(eng
        .mounts
        .iter()
        .map(|(fs, entry)| {
            (
                fs.trim_end_matches(':').to_string(),
                entry.mount_point.clone(),
            )
        })
        .collect())
}

/// The folders directly inside `path` of a drive, for the "choose which
/// folders to keep" picker. Directories only: a picker that lists a
/// hundred thousand files helps nobody, and only folders can be left out.
///
/// Paths come back the way rclone spells them — relative to the drive root,
/// which is exactly what the exclusion list stores.
#[tauri::command]
async fn list_cloud_dirs(
    state: State<'_, EngineState>,
    name: String,
    path: Option<String>,
) -> Result<Vec<String>, String> {
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    let body = json!({
        "fs": format!("{name}:"),
        "remote": path.unwrap_or_default(),
        "opt": { "dirsOnly": true },
    });
    // A cold cloud folder can take a while; the caller shows a spinner
    // rather than a frozen dialog, but it must not hang forever either.
    let out = engine::rc_raw_with_timeout(port, &pass, "operations/list", &body, 60)?;
    let mut dirs: Vec<String> = out
        .get("list")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|e| e.get("Path").and_then(Value::as_str).map(String::from))
                .collect()
        })
        .unwrap_or_default();
    dirs.sort_by_key(|d| d.to_lowercase());
    Ok(dirs)
}

/// An error as one line of log: the marker the page reads taken off, the
/// paragraphs it is written in run together, and a tail too long to be read
/// in a log cut. The whole of it is in the engine's own log either way.
fn one_line(err: &str) -> String {
    let text = err.strip_prefix(engine::SIGNIN_REFUSED).unwrap_or(err);
    let mut out = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if out.chars().count() > 300 {
        out = out.chars().take(300).collect::<String>() + "…";
    }
    out
}

/// Which folder a drive is mounted in, from what the person typed in the
/// settings dialog — and from nothing at all, which is the usual case.
///
/// Shared with the "mount at login" service, which has to arrive at exactly
/// the same folder: a unit that mounts the drive somewhere else is a second
/// copy of the drive in a place nobody looks.
fn resolve_mount_point(
    app: &AppHandle,
    name: &str,
    custom: Option<String>,
) -> Result<PathBuf, String> {
    let home = app.path().home_dir().map_err(|e| e.to_string())?;
    let custom = custom
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let Some(custom) = custom else {
        return Ok(home.join("CloudDrives").join(name));
    };
    // A bare name has exactly one sensible reading here — a folder beside
    // the other drives — and somebody who typed "GoogleDrive" into a box
    // labelled "Mount folder" meant that. Refusing it taught nobody
    // anything: the refusal arrived days later, at an auto-mount, nowhere
    // near the box.
    let plain_name = !custom.contains('/') && custom != "." && custom != "..";
    let path = match custom.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None if plain_name => home.join("CloudDrives").join(&custom),
        None => PathBuf::from(custom),
    };
    if !path.is_absolute() {
        return Err("mount folder must be an absolute path (or start with ~/)".into());
    }
    Ok(path)
}

/// Mount a drive, and write down whatever went wrong.
///
/// A failed mount used to say its piece on screen and nowhere else: after
/// an auto-mount at startup the log showed the engine coming up and then
/// silence, and the reason lived only in rclone's own engine.log, only
/// until that rotated. Whoever reads a bug report a day later has the
/// window closed and the screen gone.
///
/// The same error repeating is logged once: the retry chain goes on for as
/// long as the drive stays down, and a quarter-hour drumbeat of identical
/// lines records nothing. A different error, or the next failure after a
/// mount worked, is new and is written.
#[tauri::command]
async fn mount_remote(
    app: AppHandle,
    state: State<'_, EngineState>,
    name: String,
    mount_point: Option<String>,
    vfs: Option<Value>,
    excludes: Option<Vec<String>>,
) -> Result<String, String> {
    static LAST_FAILURE: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
    let out =
        mount_remote_inner(app.clone(), state, name.clone(), mount_point, vfs, excludes).await;
    let mut guard = LAST_FAILURE.lock().unwrap();
    let seen = guard.get_or_insert_with(HashMap::new);
    match &out {
        Ok(_) => {
            seen.remove(&name);
        }
        Err(e) => {
            if seen.get(&name) != Some(e) {
                seen.insert(name.clone(), e.clone());
                log_line(&app, &format!("mount of {name} failed: {}", one_line(e)));
            }
        }
    }
    out
}

async fn mount_remote_inner(
    app: AppHandle,
    state: State<'_, EngineState>,
    name: String,
    mount_point: Option<String>,
    vfs: Option<Value>,
    excludes: Option<Vec<String>>,
) -> Result<String, String> {
    let fs_wanted = fs_name_of(&name)?;
    let eng_port_pass = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    // Refuse to mount a remote that is already mounted anywhere on the
    // system: two VFS caches over one remote can corrupt files.
    //
    // The name is read out of the /proc/mounts source, which rclone writes
    // as "gdrive:" for the drives Monti makes — but as the wrapped path for
    // an alias remote, where nothing carries the name at all. So the daemon
    // is asked as well: it knows every mount it made under the name it made
    // it under, whichever backend that is.
    let mounted_here = engine::rc_raw_with_timeout(
        eng_port_pass.0,
        &eng_port_pass.1,
        "mount/listmounts",
        &json!({}),
        5,
    )
    .ok()
    .and_then(|v| {
        v.get("mountPoints")
            .and_then(Value::as_array)
            .map(|points| {
                points
                    .iter()
                    .filter(|m| m.get("Fs").and_then(Value::as_str) == Some(fs_wanted.as_str()))
                    .filter_map(|m| {
                        m.get("MountPoint")
                            .and_then(Value::as_str)
                            .map(String::from)
                    })
                    .next()
            })
    })
    .flatten();
    if let Some(point) = mounted_here {
        return Err(format!(
            "\"{name}\" is already mounted at {point}. \
             Use that folder, or unmount it first."
        ));
    }
    if let Some(existing) = read_proc_mounts().into_iter().find(|m| m.remote == name) {
        return Err(format!(
            "\"{name}\" is already mounted at {} (outside Monti). \
             Use that folder, or unmount it there first.",
            existing.mount_point
        ));
    }
    let mount_point = resolve_mount_point(&app, &name, mount_point)?;
    let created_dir = !mount_point.exists();
    fs::create_dir_all(&mount_point).map_err(|e| e.to_string())?;
    // If anything below fails, don't leave behind an empty folder we
    // created ourselves.
    let cleanup = |err: String| {
        if created_dir {
            let _ = fs::remove_dir(&mount_point);
        }
        err
    };
    // FUSE needs an empty directory to mount over.
    if fs::read_dir(&mount_point)
        .map_err(|e| cleanup(e.to_string()))?
        .next()
        .is_some()
    {
        return Err(format!(
            "mount folder {} is not empty — pick an empty folder",
            mount_point.display()
        ));
    }
    // Asked once, here, rather than guessed from the backend's name: the
    // list of backends that can report changes moves with rclone, and the
    // drive itself knows the answer.
    let polls = remote_reports_changes(eng_port_pass.0, &eng_port_pass.1, &fs_wanted);
    let entry = MountEntry {
        mount_point: mount_point.display().to_string(),
        vfs_opt: build_vfs_opt(&app, vfs.as_ref(), polls),
        excludes: excludes.unwrap_or_default(),
    };
    let mut eng = state.0.lock().unwrap();
    engine::mount_guarded(eng.port, &eng.pass, &fs_wanted, &entry).map_err(cleanup)?;
    eng.mounts.insert(fs_wanted, entry);
    eng.record_saved = save_engine_file(&app, &eng);
    log_line(
        &app,
        &format!(
            "mounted {name}: at {}{}",
            mount_point.display(),
            // Worth a few words in the log: it is the difference between a
            // file manager that opens a cloud folder instantly and one that
            // stops to ask the cloud every five minutes, and the drive, not
            // Monti, is what decides which happens.
            if polls {
                " (listings kept for an hour: this drive reports its changes)"
            } else {
                ""
            }
        ),
    );
    sidebar_add(&app, &name, &mount_point.display().to_string());
    Ok(mount_point.display().to_string())
}

/// Whether a drive tells rclone when something in it changes — the feature
/// rclone calls ChangeNotify, and the thing that decides how long a
/// directory listing may be trusted. Google Drive, Dropbox and OneDrive
/// have it; an S3 bucket or a WebDAV server does not.
///
/// A drive that cannot be reached answers nothing, and nothing means no:
/// the cautious cache is the one that cannot show stale folders.
fn remote_reports_changes(port: u16, pass: &str, fs: &str) -> bool {
    engine::rc_raw_with_timeout(port, pass, "operations/fsinfo", &json!({ "fs": fs }), 10)
        .ok()
        .and_then(|v| {
            v.get("Features")
                .and_then(|f| f.get("ChangeNotify"))
                .and_then(Value::as_bool)
        })
        .unwrap_or(false)
}

#[tauri::command]
async fn unmount_remote(
    app: AppHandle,
    state: State<'_, EngineState>,
    mount_point: String,
    force: Option<bool>,
) -> Result<(), String> {
    let mut eng = state.0.lock().unwrap();
    // Unmounting while the writeback queue is busy risks the user
    // shutting down before the cache ever gets another chance to flush.
    // The UI turns this marker into a confirm dialog and retries with
    // force=true.
    if force != Some(true) {
        if let Some((fs_name, _)) = eng
            .mounts
            .iter()
            .find(|(_, e)| e.mount_point == mount_point)
        {
            let pending = engine::pending_uploads(eng.port, &eng.pass, fs_name);
            if pending > 0 {
                return Err(format!("UPLOADS_PENDING:{pending}"));
            }
        }
    }
    rc_raw(
        eng.port,
        &eng.pass,
        "mount/unmount",
        &json!({ "mountPoint": mount_point }),
    )?;
    eng.mounts.retain(|e_key, e| {
        let _ = e_key;
        e.mount_point != mount_point
    });
    // The folder is a plain empty directory again, and a save into it would
    // now land on the local disk instead of the cloud. Close it.
    engine::close_mount_folder(&mount_point);
    eng.record_saved = save_engine_file(&app, &eng);
    log_line(&app, &format!("unmounted {mount_point}"));
    sidebar_forget(&app, &mount_point);
    Ok(())
}

/// Unmount an rclone mount that was made outside Monti (systemd unit,
/// manual `rclone mount`). Validated against /proc/mounts so this can
/// never be pointed at an arbitrary path.
/// Clear a mount point the kernel still lists but the engine has forgotten.
///
/// This is what a dead rclone leaves behind: the FUSE endpoint stays in
/// /proc/mounts with nothing answering it, every program that opens the
/// folder gets "Transport endpoint is not connected", and mounting the
/// drive again is refused — the guard against two mounts of one remote
/// sees a live mount sitting there. Lazily unmounting the corpse is the
/// only way back, and it is what the watchdog does before each attempt.
///
/// Both halves are checked first: the kernel must list the folder, and the
/// engine must not. A mount the daemon still owns is a live mount, whoever
/// made it, and this never touches one. Nothing there at all is not an
/// error — it is the good case, and it answers false.
#[tauri::command]
async fn clear_dead_mount(
    app: AppHandle,
    state: State<'_, EngineState>,
    mount_point: String,
) -> Result<bool, String> {
    let point = canonical_mount_point(&mount_point);
    if !read_proc_mounts()
        .iter()
        .any(|m| canonical_mount_point(&m.mount_point) == point)
    {
        return Ok(false);
    }
    let (port, pass) = {
        let eng = state.0.lock().unwrap();
        (eng.port, eng.pass.clone())
    };
    let listed = engine::rc_raw_with_timeout(port, &pass, "mount/listmounts", &json!({}), 5)?;
    let owned_by_engine = listed
        .get("mountPoints")
        .and_then(Value::as_array)
        .map(|points| {
            points.iter().any(|m| {
                m.get("MountPoint")
                    .and_then(Value::as_str)
                    .map(canonical_mount_point)
                    .as_deref()
                    == Some(point.as_str())
            })
        })
        .unwrap_or(false);
    if owned_by_engine {
        return Err("the engine still owns this mount".into());
    }
    for bin in ["fusermount3", "fusermount"] {
        match Command::new(bin).args(["-uz", &mount_point]).output() {
            Ok(out) if out.status.success() => {
                log_line(&app, &format!("cleared the dead mount at {mount_point}"));
                return Ok(true);
            }
            Ok(out) => {
                return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
            }
            Err(_) => continue, // binary not found, try the next name
        }
    }
    Err("fusermount not found".into())
}

#[tauri::command]
async fn unmount_external(mount_point: String) -> Result<(), String> {
    if !read_proc_mounts()
        .iter()
        .any(|m| m.mount_point == mount_point)
    {
        return Err("not an rclone mount".into());
    }
    for bin in ["fusermount3", "fusermount"] {
        match Command::new(bin).args(["-uz", &mount_point]).output() {
            Ok(out) if out.status.success() => return Ok(()),
            Ok(out) => {
                return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
            }
            Err(_) => continue, // binary not found, try the next name
        }
    }
    Err("fusermount not found".into())
}

// ---------- mount at login (a systemd user service per drive) ----------

/// Where a helper the unit needs actually lives. Looked up now rather than
/// written as a guess: Debian and Arch disagree about `/bin` against
/// `/usr/bin`, and a unit file is read long after it is written.
fn tool_path(names: &[&str]) -> Option<PathBuf> {
    let path = std::env::var("PATH").unwrap_or_default();
    let dirs = path
        .split(':')
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .chain(["/usr/bin", "/bin"].map(PathBuf::from));
    for dir in dirs {
        for name in names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Run one `systemctl --user …`, giving back (success, stdout, stderr).
fn systemctl(args: &[&str]) -> Result<(bool, String, String), String> {
    let out = Command::new("systemctl")
        .arg("--user")
        .args(args)
        .output()
        .map_err(|e| format!("systemctl could not be run: {e}"))?;
    Ok((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).trim().to_string(),
        String::from_utf8_lossy(&out.stderr).trim().to_string(),
    ))
}

/// Whether this machine has a systemd user manager to talk to at all.
///
/// Not every Monti runs on one: a Flatpak sandbox has no systemctl, and a
/// container or a non-systemd distribution has no user bus. The switch is
/// hidden there rather than offered and then failing — `is-system-running`
/// answers a word on a working bus and complains on a missing one, and the
/// exit code is non-zero in both cases (a degraded system is still a
/// system), so the word is what gets read.
fn user_systemd_ready() -> bool {
    let Ok((_, state, _)) = systemctl(&["is-system-running"]) else {
        return false;
    };
    matches!(
        state.as_str(),
        "running" | "degraded" | "starting" | "initializing" | "maintenance" | "stopping"
    )
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct BootStatus {
    /// Whether a systemd user service is possible on this machine.
    supported: bool,
    unit_name: String,
    path: String,
    /// A unit of ours is on disk.
    installed: bool,
    /// A unit with our name is on disk that Monti did not write.
    foreign: bool,
    /// systemd will start it at login.
    enabled: bool,
    /// It is running right now.
    active: bool,
}

/// The unit's name and full path for one drive.
fn unit_file_for(app: &AppHandle, name: &str) -> Result<(String, PathBuf), String> {
    // The name becomes a file name. rclone itself forbids a slash in a
    // remote name; refuse the rest of what could walk out of the directory.
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.starts_with('.') {
        return Err(format!("invalid remote name: {name:?}"));
    }
    let config = app.path().config_dir().map_err(|e| e.to_string())?;
    let unit = boot::unit_name(name);
    let path = boot::unit_dir(&config).join(&unit);
    Ok((unit, path))
}

fn boot_status_of(app: &AppHandle, name: &str) -> Result<BootStatus, String> {
    let (unit, path) = unit_file_for(app, name)?;
    let text = fs::read_to_string(&path).ok();
    let ours = text.as_deref().map(boot::is_ours);
    let supported = user_systemd_ready();
    let ask = |what: &str| {
        supported
            .then(|| systemctl(&[what, &unit]).ok())
            .flatten()
            .map(|(_, stdout, _)| stdout)
            .unwrap_or_default()
    };
    Ok(BootStatus {
        supported,
        installed: ours == Some(true),
        foreign: ours == Some(false),
        enabled: ask("is-enabled") == "enabled",
        active: ask("is-active") == "active",
        unit_name: unit,
        path: path.display().to_string(),
    })
}

#[tauri::command(async)]
fn boot_status(app: AppHandle, name: String) -> Result<BootStatus, String> {
    boot_status_of(&app, &name)
}

/// The drives that have a unit of ours, each with the name of its unit —
/// for the cards, where a drive mounted by its own service looks exactly
/// like one somebody mounted by hand, and those two deserve different
/// words. The unit's name travels with it because the one useful thing to
/// say about a service that is not running is where to read why.
#[tauri::command(async)]
fn boot_drives(app: AppHandle) -> HashMap<String, String> {
    let Ok(config) = app.path().config_dir() else {
        return HashMap::new();
    };
    let Ok(entries) = fs::read_dir(boot::unit_dir(&config)) else {
        return HashMap::new();
    };
    entries
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with(boot::UNIT_PREFIX)
        })
        .filter_map(|e| {
            let unit = e.file_name().to_string_lossy().into_owned();
            let text = fs::read_to_string(e.path()).ok()?;
            boot::is_ours(&text)
                .then(|| boot::drive_of(&text))
                .flatten()
                .map(|drive| (drive, unit))
        })
        .collect()
}

/// Everything the unit needs to say, gathered from the same places an
/// ordinary mount gets it from.
async fn boot_spec(
    app: &AppHandle,
    state: &State<'_, EngineState>,
    name: &str,
    mount_point: Option<String>,
    vfs: Option<Value>,
    excludes: Option<Vec<String>>,
) -> Result<boot::Spec, String> {
    let fs_name = fs_name_of(name)?;
    let rclone = find_rclone(app).ok_or("rclone was not found on this computer")?;
    let config =
        config_lock::config_file(&rclone).ok_or("rclone did not say where its config file is")?;
    // A unit cannot answer a password prompt, and rclone would sit there
    // waiting for one until systemd gave up. Better to say so than to leave
    // a service that fails at every login.
    if config_lock::is_encrypted(&config) {
        return Err(
            "Your rclone config is password-protected, so a service cannot open it at login. \
             Take the password off the config, or mount this drive from Monti."
                .into(),
        );
    }
    let cache_dir = app
        .path()
        .cache_dir()
        .map_err(|e| e.to_string())?
        .join("rclone");
    let point = resolve_mount_point(app, name, mount_point)?;
    // The live mount is the best source of truth when there is one: it
    // carries the options this drive is actually mounted with. Otherwise
    // the options are built exactly as a mount would build them.
    let (port, pass, live) = {
        let eng = state.0.lock().unwrap();
        (
            eng.port,
            eng.pass.clone(),
            eng.mounts.get(&fs_name).cloned(),
        )
    };
    let (vfs_opt, excludes) = match live {
        Some(entry) => (entry.vfs_opt, entry.excludes),
        None => {
            let polls = remote_reports_changes(port, &pass, &fs_name);
            (
                build_vfs_opt(app, vfs.as_ref(), polls),
                excludes.unwrap_or_default(),
            )
        }
    };
    Ok(boot::Spec {
        drive: name.to_string(),
        fs: fs_name,
        mount_point: point.display().to_string(),
        rclone,
        config,
        cache_dir,
        vfs_opt,
        excludes,
        fusermount: tool_path(&["fusermount3", "fusermount"]),
        mkdir: tool_path(&["mkdir"]),
        portable: false,
        app_version: app.package_info().version.to_string(),
    })
}

/// Write the unit, switch it on, and mount the drive through it.
///
/// The drive must not be mounted when this runs: two VFS caches over one
/// remote can corrupt files, which is why mounting is refused in the same
/// case. The window unmounts first and says so.
#[tauri::command]
async fn install_boot_unit(
    app: AppHandle,
    state: State<'_, EngineState>,
    name: String,
    mount_point: Option<String>,
    vfs: Option<Value>,
    excludes: Option<Vec<String>>,
) -> Result<BootStatus, String> {
    let status = boot_status_of(&app, &name)?;
    if !status.supported {
        return Err(
            "This computer has no systemd user session, so Monti cannot add a service.".into(),
        );
    }
    if status.foreign {
        return Err(format!(
            "There is already a service called {} that Monti did not write. \
             Remove or rename it first.",
            status.unit_name
        ));
    }
    if let Some(m) = read_proc_mounts().into_iter().find(|m| m.remote == name) {
        return Err(format!(
            "\"{name}\" is mounted at {} — unmount it before handing it to a service.",
            m.mount_point
        ));
    }
    let spec = boot_spec(&app, &state, &name, mount_point, vfs, excludes).await?;
    // The same two conditions an ordinary mount has: the folder exists, and
    // FUSE has nothing to mount over. Said here, where the person is
    // looking, instead of in a journal they would have to go and find.
    let point = PathBuf::from(&spec.mount_point);
    fs::create_dir_all(&point).map_err(|e| e.to_string())?;
    if fs::read_dir(&point)
        .map_err(|e| e.to_string())?
        .next()
        .is_some()
    {
        return Err(format!(
            "mount folder {} is not empty — pick an empty folder",
            point.display()
        ));
    }
    let path = PathBuf::from(&status.path);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    fs::write(&path, boot::unit_text(&spec)).map_err(|e| e.to_string())?;
    let (ok, _, err) = systemctl(&["daemon-reload"])?;
    if !ok {
        let _ = fs::remove_file(&path);
        return Err(one_line(&err));
    }
    let (ok, _, err) = systemctl(&["enable", "--now", &status.unit_name])?;
    if !ok {
        // Leave nothing half-done: a unit that could not start is a unit
        // nobody asked for.
        let _ = systemctl(&["disable", &status.unit_name]);
        let _ = fs::remove_file(&path);
        let _ = systemctl(&["daemon-reload"]);
        return Err(format!(
            "{} (see: journalctl --user -u {})",
            one_line(&err),
            status.unit_name
        ));
    }
    log_line(
        &app,
        &format!(
            "{name} now mounts at login through {} (at {})",
            status.unit_name, spec.mount_point
        ),
    );
    boot_status_of(&app, &name)
}

/// Keep an installed unit in step with the drive's settings.
///
/// Called when the settings dialog is saved. The file is rewritten and
/// nothing is restarted: the dialog promises that cache and folder changes
/// apply on the next mount, and quietly unmounting a drive somebody is
/// using would be a worse surprise than a flag that waits.
#[tauri::command]
async fn refresh_boot_unit(
    app: AppHandle,
    state: State<'_, EngineState>,
    name: String,
    mount_point: Option<String>,
    vfs: Option<Value>,
    excludes: Option<Vec<String>>,
) -> Result<(), String> {
    let status = boot_status_of(&app, &name)?;
    if !status.installed {
        return Ok(());
    }
    let spec = boot_spec(&app, &state, &name, mount_point, vfs, excludes).await?;
    fs::write(&status.path, boot::unit_text(&spec)).map_err(|e| e.to_string())?;
    let _ = systemctl(&["daemon-reload"]);
    Ok(())
}

/// The same drive, written out for a machine Monti will never see.
///
/// The honest answer to "what about my server": not a second remote-control
/// product, but the thing that was assembled here, in a form that can be
/// carried there. Paths become `%h/…`, so the file fits whichever user
/// runs it, and rclone is named at the place a distribution puts it rather
/// than at the copy inside this app's data directory.
///
/// No secret of any kind is in the result. The sign-in cannot be exported —
/// it is a token in rclone's config — and the text says how to get it there
/// safely instead of pretending the problem is not there.
#[tauri::command]
async fn export_mount(
    app: AppHandle,
    state: State<'_, EngineState>,
    name: String,
    mount_point: Option<String>,
    vfs: Option<Value>,
    excludes: Option<Vec<String>>,
) -> Result<String, String> {
    let mut spec = boot_spec(&app, &state, &name, mount_point.clone(), vfs, excludes).await?;
    spec.portable = true;
    spec.rclone = PathBuf::from("/usr/bin/rclone");
    spec.config = PathBuf::from("%h/.config/rclone/rclone.conf");
    spec.cache_dir = PathBuf::from("%h/.cache/rclone");
    // The folder on the other machine: the one chosen here if it sits in
    // the home directory, because that is a choice worth carrying over, and
    // the default beside the other drives otherwise. An absolute path
    // somewhere else — /mnt/work — is left exactly as it is: on a server
    // that is usually the point.
    let home = app.path().home_dir().map_err(|e| e.to_string())?;
    spec.mount_point = match Path::new(&spec.mount_point).strip_prefix(&home) {
        Ok(rest) => format!("%h/{}", rest.display()),
        Err(_) => spec.mount_point,
    };
    // Helpers are named where that machine keeps them, not where this one
    // does; both lines tolerate being wrong, and /usr/bin is the common
    // answer on the kind of machine this text is going to.
    spec.fusermount = Some(PathBuf::from("/usr/bin/fusermount3"));
    spec.mkdir = Some(PathBuf::from("/usr/bin/mkdir"));
    Ok(boot::export_text(&spec))
}

/// Switch it off again: stop the service, forget it, delete the file.
#[tauri::command(async)]
fn remove_boot_unit(app: AppHandle, name: String) -> Result<(), String> {
    let status = boot_status_of(&app, &name)?;
    if status.foreign {
        return Err(format!(
            "{} was not written by Monti — remove it yourself.",
            status.unit_name
        ));
    }
    if !status.installed {
        return Ok(());
    }
    let (ok, _, err) = systemctl(&["disable", "--now", &status.unit_name])?;
    // A unit that was never enabled, or one systemd has already forgotten,
    // is not an error worth stopping for — the file still has to go.
    if !ok && !err.is_empty() {
        log_line(
            &app,
            &format!("stopping {}: {}", status.unit_name, one_line(&err)),
        );
    }
    fs::remove_file(&status.path).map_err(|e| e.to_string())?;
    let _ = systemctl(&["daemon-reload"]);
    log_line(
        &app,
        &format!(
            "{name} no longer mounts at login ({} removed)",
            status.unit_name
        ),
    );
    Ok(())
}

// ---------- app settings ----------

fn autostart_file(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app
        .path()
        .config_dir()
        .map_err(|e| e.to_string())?
        .join("autostart")
        .join("monti.desktop"))
}

#[tauri::command(async)]
fn get_autostart(app: AppHandle) -> bool {
    autostart_file(&app).map(|p| p.is_file()).unwrap_or(false)
}

/// Start Monti on login via the XDG autostart spec (KDE, GNOME, XFCE, …).
#[tauri::command(async)]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let file = autostart_file(&app)?;
    if !enabled {
        if file.exists() {
            fs::remove_file(&file).map_err(|e| e.to_string())?;
        }
        return Ok(());
    }
    // Inside an AppImage current_exe() is the throwaway squashfs mount under
    // /tmp/.mount_*; $APPIMAGE holds the real, persistent file the user runs.
    let exe = match std::env::var_os("APPIMAGE") {
        Some(p) if !p.is_empty() => PathBuf::from(p),
        _ => std::env::current_exe().map_err(|e| e.to_string())?,
    };
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    // --hidden: logging in should bring the drives up, not a window. The
    // window is one click away — from the tray, or by starting Monti again.
    let entry = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Monti\n\
         Comment=Mount your clouds\n\
         Exec=\"{}\" --hidden\n\
         Icon=monti\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n",
        exe.display()
    );
    fs::write(&file, entry).map_err(|e| e.to_string())
}

#[tauri::command]
fn set_close_to_tray(flags: State<Flags>, enabled: bool) {
    flags.close_to_tray.store(enabled, Ordering::Relaxed);
}

/// The sidebar files, in the places this desktop keeps them. None when the
/// platform directories are unreadable, which is not worth an error: a
/// missing sidebar entry is a cosmetic loss, never a failed mount.
fn sidebar_places(app: &AppHandle) -> Option<places::Places> {
    let path = app.path();
    Some(places::Places::new(
        &path.config_dir().ok()?,
        &path.home_dir().ok()?,
        &path.app_data_dir().ok()?,
    ))
}

/// Put a drive in the sidebar, if that is what the person asked for.
fn sidebar_add(app: &AppHandle, name: &str, mount_point: &str) {
    if !app.state::<Flags>().sidebar.load(Ordering::Relaxed) {
        return;
    }
    if let Some(places) = sidebar_places(app) {
        places.add(mount_point, name);
    }
}

/// Take a drive back out of the sidebar. Done whatever the preference says:
/// turning the switch off must not strand the entries already written, and
/// a folder that is no longer a drive has no business being a place.
fn sidebar_forget(app: &AppHandle, mount_point: &str) {
    if let Some(places) = sidebar_places(app) {
        places.forget(mount_point);
    }
}

#[tauri::command]
fn set_sidebar_links(app: AppHandle, state: State<'_, EngineState>, enabled: bool) {
    app.state::<Flags>()
        .sidebar
        .store(enabled, Ordering::Relaxed);
    let Some(places) = sidebar_places(&app) else {
        return;
    };
    if !enabled {
        places.forget_all();
        return;
    }
    // Switched on with drives already mounted: they belong there now, not
    // after the next mount.
    let mounted: Vec<(String, String)> = {
        let eng = state.0.lock().unwrap();
        eng.mounts
            .iter()
            .map(|(fs, entry)| {
                (
                    fs.split(':').next().unwrap_or(fs).to_string(),
                    entry.mount_point.clone(),
                )
            })
            .collect()
    };
    for (name, point) in mounted {
        places.add(&point, &name);
    }
}

#[tauri::command]
fn set_keep_mounts(flags: State<Flags>, enabled: bool) {
    flags.keep_mounts.store(enabled, Ordering::Relaxed);
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    app_version: String,
    rclone_version: Option<String>,
    rclone_path: Option<String>,
    config_path: Option<String>,
    /// So the interface can show `~/CloudDrives/photos` instead of the whole
    /// path — the same folder written the way people write it.
    home: Option<String>,
    tray_available: bool,
}

#[tauri::command]
async fn app_info(app: AppHandle, flags: State<'_, Flags>) -> Result<AppInfo, String> {
    let rclone = find_rclone(&app);
    let rclone_version = rclone.as_ref().and_then(|p| {
        Command::new(p)
            .arg("version")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| s.lines().next().map(str::to_string))
    });
    // `rclone config file` prints a header line, then the path.
    let config_path = rclone.as_ref().and_then(|p| {
        Command::new(p)
            .args(["config", "file"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| s.lines().last().map(str::to_string))
    });
    Ok(AppInfo {
        app_version: app.package_info().version.to_string(),
        rclone_version,
        rclone_path: rclone.map(|p| p.display().to_string()),
        config_path,
        home: app.path().home_dir().ok().map(|p| p.display().to_string()),
        tray_available: flags.tray_ok.load(Ordering::Relaxed),
    })
}

// ---------- problem report ----------

/// Words that introduce something nobody should paste into a bug tracker.
/// The logs are written to hold no secrets, which is exactly why a stray
/// one would go unnoticed — so the report is scrubbed on the way out as
/// well, and the person sees the scrubbed text before it goes anywhere.
const SECRET_WORDS: [&str; 10] = [
    "token",
    "password",
    "passwd",
    "secret",
    "client_secret",
    "authorization",
    "cookie",
    "api_key",
    "access_key",
    "credential",
];

/// Redact anything that looks like a secret, and write the home directory
/// as `~` so a report does not hand over somebody's account name.
fn scrub(text: &str, home: Option<&str>) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let line = match home {
            Some(h) if !h.is_empty() => line.replace(h, "~"),
            _ => line.to_string(),
        };
        let low = line.to_lowercase();
        let hit = SECRET_WORDS
            .iter()
            .find_map(|w| low.find(w).map(|i| i + w.len()));
        let cleaned = match hit {
            // Keep the name of the thing, drop its value: "token=ya29.A0…"
            // becomes "token=<redacted>", which still says which field the
            // line was about.
            Some(after) => match line[after..].find(['=', ':']) {
                Some(sep) => format!("{}<redacted>", &line[..after + sep + 1]),
                None => line,
            },
            None => line,
        };
        out.push_str(&cleaned);
        out.push('\n');
    }
    out
}

/// The last `n` lines of a file, or a note saying why there are none.
fn log_tail(path: Option<PathBuf>, n: usize) -> String {
    let Some(path) = path else {
        return "(no path)".into();
    };
    match fs::read_to_string(&path) {
        Ok(body) => {
            let lines: Vec<&str> = body.lines().collect();
            let from = lines.len().saturating_sub(n);
            lines[from..].join("\n")
        }
        Err(e) => format!("(cannot read: {e})"),
    }
}

fn first_line_of(path: &str, key: &str) -> Option<String> {
    fs::read_to_string(path).ok().and_then(|s| {
        s.lines()
            .find(|l| l.starts_with(key))
            .map(|l| l[key.len()..].trim_matches(['=', '"']).to_string())
    })
}

/// What the rendering setting is, and what it amounts to on this machine.
///
/// Two separate answers on purpose: "auto" can mean either path, and a user
/// looking at a blank-window workaround needs to know which one they got.
#[tauri::command]
fn render_mode() -> Value {
    let (preference, accelerated) = render::state();
    json!({
        "preference": preference,
        "accelerated": accelerated,
        "fellBack": render::fallback_reason().is_some(),
    })
}

/// Save the rendering preference: "auto", "on" or "off". Read on the next
/// start, because the webview is created before there is a window to ask.
#[tauri::command]
fn set_render_mode(value: String) -> Result<(), String> {
    render::set_preference(&value)
}

/// Everything a bug report needs, in one block a person can read before
/// they paste it.
///
/// Asking somebody to find `~/.local/share/io.github.stektus.monti/monti.log`
/// is a good way not to receive a bug report. This builds the whole thing —
/// versions, the desktop underneath, the drives by name and type, and the
/// tail of both logs — scrubbed, and hands it back for the person to look
/// at and copy.
#[tauri::command]
async fn problem_report(app: AppHandle, state: State<'_, EngineState>) -> Result<String, String> {
    let home = app.path().home_dir().ok().map(|p| p.display().to_string());
    let rclone = find_rclone(&app);
    let rclone_version = rclone
        .as_ref()
        .and_then(|p| {
            Command::new(p)
                .arg("version")
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .and_then(|s| s.lines().next().map(str::to_string))
        })
        .unwrap_or_else(|| "not found".into());

    let (port_known, mounts) = {
        let eng = state.0.lock().unwrap();
        (eng.port != 0, eng.mounts.clone())
    };

    let mut r = String::new();
    r.push_str("--- Monti problem report ---\n");
    r.push_str(&format!("Monti        {}\n", app.package_info().version));
    r.push_str(&format!("rclone       {rclone_version}\n"));
    r.push_str(&format!(
        "engine       {}\n",
        if port_known { "running" } else { "not running" }
    ));
    r.push_str(&format!(
        "distro       {}\n",
        first_line_of("/etc/os-release", "PRETTY_NAME").unwrap_or_else(|| "unknown".into())
    ));
    r.push_str(&format!(
        "kernel       {}\n",
        fs::read_to_string("/proc/sys/kernel/osrelease")
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "unknown".into())
    ));
    r.push_str(&format!(
        "desktop      {} on {}\n",
        std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "?".into()),
        std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "?".into())
    ));
    r.push_str(&render::report_line());
    r.push_str(&format!(
        "package      {}\n",
        if std::env::var_os("APPIMAGE").is_some() {
            "AppImage"
        } else {
            "system package or build"
        }
    ));
    r.push_str(&format!("arch         {}\n", std::env::consts::ARCH));

    r.push_str(&format!("\nMounts made by Monti ({})\n", mounts.len()));
    for (name, entry) in &mounts {
        let excl = entry.excludes.len();
        r.push_str(&format!(
            "  {name} -> {}{}\n",
            entry.mount_point,
            if excl > 0 {
                format!("  ({excl} folder(s) left out)")
            } else {
                String::new()
            }
        ));
    }

    r.push_str("\n--- monti.log (last 120 lines) ---\n");
    r.push_str(&log_tail(
        app.path().app_data_dir().ok().map(|d| d.join("monti.log")),
        120,
    ));
    r.push_str("\n\n--- engine.log (last 80 lines) ---\n");
    r.push_str(&log_tail(engine::engine_log_path(&app), 80));
    r.push('\n');

    Ok(scrub(&r, home.as_deref()))
}

// ---------- tray ----------

/// One drive as the tray shows it.
#[derive(serde::Deserialize)]
struct TrayDrive {
    name: String,
    mounted: bool,
}

/// The words the tray shows. They arrive from the interface already
/// translated — and already counted, because "5 drives" takes three
/// different endings in Ukrainian and the rules for that live in the
/// browser's Intl, not here. Only the drive name is still substituted
/// below, since Rust is the one that decides which drives fit.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct TrayLabels {
    open: String,
    quit: String,
    status: String,
    mount: String,
    unmount: String,
    all_drives: String,
    unmount_all: String,
    tooltip: String,
}

impl TrayLabels {
    /// English, for the tray built at startup — the interface has not had a
    /// chance to say anything yet.
    fn english(engine_running: bool) -> Self {
        Self {
            open: "Open Monti".into(),
            quit: "Quit".into(),
            status: if engine_running {
                "Engine running".into()
            } else {
                "Engine stopped".into()
            },
            mount: "Mount \u{201c}{name}\u{201d}".into(),
            unmount: "Unmount \u{201c}{name}\u{201d}".into(),
            all_drives: "All drives in Monti\u{2026}".into(),
            unmount_all: "Unmount all drives".into(),
            tooltip: "Monti \u{2014} cloud drives".into(),
        }
    }
}

/// The tray menu: what is going on, and the one action per drive worth
/// having without opening the window.
fn tray_menu(
    app: &AppHandle,
    engine_running: bool,
    drives: &[TrayDrive],
    labels: &TrayLabels,
) -> tauri::Result<Menu<tauri::Wry>> {
    let show = MenuItem::with_id(app, "show", &labels.open, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", &labels.quit, true, None::<&str>)?;
    let mounted = drives.iter().filter(|d| d.mounted).count();
    // A disabled item is how a menu says something rather than offers it.
    let status = MenuItem::with_id(app, "status", &labels.status, false, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &PredefinedMenuItem::separator(app)?, &status])?;

    // A tray menu is a shortcut, not a second interface. Someone with forty
    // drives cannot pick one out of a forty-item list hanging off their
    // panel — and the menu is rebuilt on every state change, so the list
    // costs something every time. Show a handful and let the window do what
    // the window is for. Mounted drives come first: with a long list, the
    // action worth having in one click is unmounting the one that is up.
    const SHOWN: usize = 8;
    let ordered = drives
        .iter()
        .filter(|d| d.mounted)
        .chain(drives.iter().filter(|d| !d.mounted));
    for drive in ordered.take(SHOWN) {
        let (id, label) = if drive.mounted {
            (
                format!("unmount:{}", drive.name),
                labels.unmount.replace("{name}", &drive.name),
            )
        } else {
            (
                format!("mount:{}", drive.name),
                labels.mount.replace("{name}", &drive.name),
            )
        };
        menu.append(&MenuItem::with_id(
            app,
            id,
            label,
            engine_running,
            None::<&str>,
        )?)?;
    }
    if drives.len() > SHOWN {
        menu.append(&MenuItem::with_id(
            app,
            "show",
            &labels.all_drives,
            true,
            None::<&str>,
        )?)?;
    }
    // Before undocking, before suspending, before pulling the cable: the one
    // bulk action that is worth a click, and only when it would do anything.
    if mounted > 1 {
        menu.append_items(&[
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(
                app,
                "unmountall",
                &labels.unmount_all,
                engine_running,
                None::<&str>,
            )?,
        ])?;
    }
    menu.append_items(&[&PredefinedMenuItem::separator(app)?, &quit])?;
    Ok(menu)
}

/// Redraw the tray. Called by the interface whenever the drive list changes,
/// because the interface is where mount preferences live: the tray asks it to
/// act rather than acting itself.
#[tauri::command]
fn update_tray(
    app: AppHandle,
    engine_running: bool,
    drives: Vec<TrayDrive>,
    labels: TrayLabels,
) -> Result<(), String> {
    let Some(tray) = app.tray_by_id("monti-tray") else {
        return Ok(()); // no tray on this desktop; the window says it all
    };
    let menu = tray_menu(&app, engine_running, &drives, &labels).map_err(|e| e.to_string())?;
    tray.set_menu(Some(menu)).map_err(|e| e.to_string())?;
    tray.set_tooltip(Some(&labels.tooltip))
        .map_err(|e| e.to_string())
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    TrayIconBuilder::with_id("monti-tray")
        .icon(app.default_window_icon().expect("bundle has icons").clone())
        .tooltip("Monti — cloud drives")
        .menu(&tray_menu(app, true, &[], &TrayLabels::english(true))?)
        .on_menu_event(|app, event| {
            let id = event.id.as_ref();
            match id {
                "show" => {
                    if let Some(w) = app.get_webview_window("main") {
                        let _ = w.show();
                        let _ = w.unminimize();
                        let _ = w.set_focus();
                    }
                }
                "quit" => app.exit(0),
                "unmountall" => {
                    let _ = app.emit("tray-action", json!({ "action": "unmountall" }));
                }
                _ => {
                    // Mounting needs the drive's saved options, and those live
                    // in the interface — so the tray asks it to do the work,
                    // window open or not.
                    for (prefix, action) in [("mount:", "mount"), ("unmount:", "unmount")] {
                        if let Some(name) = id.strip_prefix(prefix) {
                            let _ =
                                app.emit("tray-action", json!({ "action": action, "name": name }));
                            break;
                        }
                    }
                }
            }
        })
        .build(app)?;
    Ok(())
}

// ---------- entry ----------

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // rclone asking for the config password, not a person starting Monti:
    // print it and be gone, before anything that looks like an app exists.
    if config_lock::served_askpass() {
        return;
    }
    // A bug report starts with "which version?", and the answer must not
    // require opening the window — on the machines that need reporting most,
    // the window is exactly what does not come up.
    if let Some(flag) = std::env::args().nth(1) {
        match flag.as_str() {
            "--version" | "-V" => {
                println!("monti {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            // Monti asking itself whether EGL works here. Not in --help:
            // it is not a thing to run by hand.
            render::PROBE_ARG => {
                std::process::exit(render::probe_exit_code());
            }
            "--help" | "-h" => {
                println!(
                    "monti {}\n\
                     Mount your clouds. Google Drive, Dropbox and more as local folders.\n\n\
                     Usage: monti [--hidden] [--version] [--help]\n\n\
                     --hidden   start without opening the window: drives mount and the\n\
                                app waits in the tray. Starting Monti again opens it.\n\
                                This is what the autostart entry uses.\n\n\
                     Logs live in ~/.local/share/io.github.stektus.monti/.",
                    env!("CARGO_PKG_VERSION")
                );
                return;
            }
            _ => {}
        }
    }

    // Accelerated rendering where it works, software where it does not —
    // worked out per machine, because forcing software on everyone cost
    // smooth scrolling and forcing it on nobody cost blank windows.
    // See render.rs; WEBKIT_DISABLE_DMABUF_RENDERER still wins by hand.
    render::choose();
    render::watch_for_egl_failure();

    tauri::Builder::default()
        // Must be the first plugin. A second launch (tray apps get started
        // twice all the time) focuses the existing window instead of
        // spawning a rival supervisor for the same engine.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .manage(EngineState(Mutex::new(Engine::default())))
        .manage(AuthState(Mutex::new(None)))
        .manage(PickState(Mutex::new(None)))
        .manage(Flags {
            close_to_tray: AtomicBool::new(true),
            tray_ok: AtomicBool::new(false),
            keep_mounts: AtomicBool::new(true),
            sidebar: AtomicBool::new(true),
        })
        .setup(|app| {
            let handle = app.handle().clone();

            // First line of every run. A user whose window never draws has
            // no drives, no mounts and therefore nothing in the log to send
            // with a report — that is exactly what happened with the blank
            // window on Manjaro, and it cost two rounds of questions.
            log_line(
                &handle,
                &format!(
                    "monti {} starting: session={} wayland={} x11={} appimage={}",
                    handle.package_info().version,
                    std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "?".into()),
                    std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "-".into()),
                    std::env::var("DISPLAY").unwrap_or_else(|_| "-".into()),
                    if std::env::var_os("APPIMAGE").is_some() {
                        "yes"
                    } else {
                        "no"
                    },
                ),
            );
            // Second line, before anything can go wrong: a blank-window
            // report needs to say which renderer was in use.
            log_line(&handle, &format!("rendering: {}", render::describe()));
            render::remember_app(handle.clone());

            // A drive that went away while Monti was not running — a crash,
            // a kill, a logout that unmounted it — would otherwise leave a
            // place in the file manager pointing at an empty folder. Monti
            // wrote down what it added, so exactly the stale ones go, and
            // the drives still mounted from the last session keep theirs.
            if let Some(places) = sidebar_places(&handle) {
                let live: HashSet<String> = read_proc_mounts()
                    .iter()
                    .map(|m| canonical_mount_point(&m.mount_point))
                    .collect();
                for point in places.recorded() {
                    if !live.contains(&canonical_mount_point(&point)) {
                        places.forget(&point);
                    }
                }
            }

            // libappindicator-sys PANICS (not errors) when the appindicator
            // .so is absent, which would crash the whole app on distros
            // without it. Catch the panic: no tray is a degraded mode, not
            // a fatal one.
            let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                build_tray(&handle).is_ok()
            }))
            .unwrap_or(false);
            if !ok {
                eprintln!(
                    "monti: system tray unavailable (install libayatana-appindicator \
                     for close-to-tray support); window close will quit the app"
                );
            }
            app.state::<Flags>().tray_ok.store(ok, Ordering::Relaxed);

            // The window is configured invisible and shown here, so a start
            // that is meant to be quiet never flashes one. Autostart passes
            // --hidden: logging in should get the drives mounted, not a
            // window in the way. Starting Monti again opens it — the
            // single-instance hook above turns the second launch into
            // "show" — and with a tray there is also the icon.
            let hidden = std::env::args().any(|a| a == "--hidden");
            if let Some(w) = handle.get_webview_window("main") {
                if hidden {
                    log_line(
                        &handle,
                        if ok {
                            "started hidden: waiting in the tray"
                        } else {
                            "started hidden with no tray: start Monti again to open the window"
                        },
                    );
                } else {
                    let _ = w.show();
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                // Hide to tray so mounted drives stay alive — but only when
                // a tray icon actually exists, otherwise the app would
                // become unreachable.
                let flags = window.state::<Flags>();
                if flags.tray_ok.load(Ordering::Relaxed)
                    && flags.close_to_tray.load(Ordering::Relaxed)
                {
                    let _ = window.hide();
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            engine_status,
            engine_health,
            restart_engine,
            unlock_config,
            config_encryption,
            set_config_password,
            change_config_password,
            remove_config_password,
            install_rclone,
            start_engine,
            rc,
            list_remotes,
            create_remote,
            reconnect_remote,
            update_remote_key,
            remote_credentials,
            update_remote_credentials,
            cancel_create_remote,
            choose_drive,
            delete_remote,
            vfs_cache_size,
            outbox,
            outbox_send_now,
            remote_about,
            drive_reachable,
            cache_info,
            disk_free,
            notify_user,
            bandwidth_limit,
            transfer_history,
            lost_mounts,
            sync::sync_pairs,
            sync::sync_pair_save,
            sync::sync_pair_remove,
            sync::sync_estimate,
            sync::sync_run,
            sync::sync_progress,
            sync::sync_finished,
            sync::sync_stop,
            sync::sync_conflicts,
            sync::sync_resolve,
            watch::watch_sync_pairs,
            watch::watch_status,
            clear_vfs_cache,
            list_cloud_dirs,
            pick_folder,
            pick_file,
            ssh_keys,
            supports_links,
            share_link,
            own_mounts,
            update_tray,
            mount_remote,
            unmount_remote,
            unmount_external,
            clear_dead_mount,
            list_system_mounts,
            boot_status,
            boot_drives,
            install_boot_unit,
            export_mount,
            refresh_boot_unit,
            remove_boot_unit,
            open_folder,
            open_link,
            get_autostart,
            set_autostart,
            set_close_to_tray,
            set_keep_mounts,
            set_sidebar_links,
            app_info,
            problem_report,
            render_mode,
            set_render_mode,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                let state: State<EngineState> = app.state();
                let mut eng = state.0.lock().unwrap();
                // A dangling authorization must not ride into the next
                // session on a surviving daemon.
                let auth: State<AuthState> = app.state();
                if let Some(jobid) = auth
                    .0
                    .lock()
                    .unwrap()
                    .take()
                    .map(|c| c.jobid)
                    .filter(|&j| j > 0)
                {
                    let _ = rc_raw(eng.port, &eng.pass, "job/stop", &json!({ "jobid": jobid }));
                }
                // "Keep drives mounted": if anything is mounted and the
                // user asked for it, leave the daemon running — the next
                // session re-adopts it via the engine file.
                let keep = app.state::<Flags>().keep_mounts.load(Ordering::Relaxed);
                let has_mounts = eng.port != 0
                    && rc_raw(eng.port, &eng.pass, "mount/listmounts", &json!({}))
                        .ok()
                        .and_then(|v| {
                            v.get("mountPoints")
                                .and_then(Value::as_array)
                                .map(|a| !a.is_empty())
                        })
                        .unwrap_or(false);
                // Only when the record survived: without engine.json the
                // next launch cannot find this daemon, adopts nothing, and
                // starts another one — one stray rclone per launch for as
                // long as the disk stays full.
                if keep && has_mounts && eng.record_saved {
                    eng.child = None; // drop the handle; the process lives on
                } else {
                    // Bounded drain: give the writeback queue up to 15s
                    // before the daemon goes down. (The cache would survive
                    // and resume on next mount, but only if there IS a next
                    // mount — don't gamble when quitting for good.)
                    for _ in 0..15 {
                        let busy = eng.mounts.keys().any(|fs_name| {
                            engine::pending_uploads(eng.port, &eng.pass, fs_name) > 0
                        });
                        if !busy {
                            break;
                        }
                        thread::sleep(Duration::from_secs(1));
                    }
                    stop_engine_locked(app, &mut eng);
                    // The drives are going down with the daemon, so the
                    // places that point at them go too.
                    if let Some(places) = sidebar_places(app) {
                        places.forget_all();
                    }
                }
            }
        });
}

#[cfg(test)]
mod name_tests {
    use super::fs_name_of;

    /// Only the Add-cloud dialog ever checked the name it was given. Every
    /// other command turned whatever arrived into "<name>:" and handed it to
    /// rclone, which reads a connection string there — a backend of the
    /// caller's choosing, pointed anywhere.
    #[test]
    fn a_connection_string_is_not_a_drive_name() {
        assert!(fs_name_of(":local:").is_err());
        assert!(fs_name_of(":alias,remote=/etc:").is_err());
        assert!(fs_name_of("gdrive:/etc").is_err());
        assert!(fs_name_of("../../etc").is_err());
        assert!(fs_name_of("").is_err());
        assert!(fs_name_of("-x").is_err());

        // Configs written by hand hold names like these, and refusing them
        // would lock people out of drives they already have.
        assert_eq!(fs_name_of("gdrive").unwrap(), "gdrive:");
        assert_eq!(fs_name_of("My Drive").unwrap(), "My Drive:");
        assert_eq!(fs_name_of("work.backup").unwrap(), "work.backup:");
    }
}

#[cfg(test)]
mod report_tests {
    use super::scrub;

    /// A report is meant to be pasted into a public issue, so the one thing
    /// it must never carry is the thing that would let a stranger into
    /// somebody's cloud.
    #[test]
    fn secrets_are_cut_out_of_a_report() {
        let src = "\
GET /drive failed: token=ya29.a0AfB_very_long_secret_value
Authorization: Bearer abc.def.ghi
password: hunter2
client_secret = GOCSPX-nope
mounted gdrive at /home/ann/CloudDrives/gdrive
";
        let out = scrub(src, Some("/home/ann"));

        for leak in [
            "ya29.a0AfB_very_long_secret_value",
            "abc.def.ghi",
            "hunter2",
            "GOCSPX-nope",
        ] {
            assert!(
                !out.contains(leak),
                "the report still carries {leak}:\n{out}"
            );
        }
        // The field names survive, or the line stops saying what it was about.
        assert!(out.contains("token=<redacted>"), "{out}");
        assert!(out.contains("password:<redacted>"), "{out}");

        // A home directory names its owner. Reports go to strangers.
        assert!(!out.contains("/home/ann"), "{out}");
        assert!(out.contains("~/CloudDrives/gdrive"), "{out}");

        // And a line with nothing to hide is left exactly as it was.
        assert!(out.contains("mounted gdrive at"), "{out}");
    }

    #[test]
    fn an_ordinary_log_survives_untouched() {
        let src = "2026-11-14 21:44 monti 0.9.11 starting\nengine started (pid 42, port 1234)\n";
        assert_eq!(scrub(src, None), src);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Child, Command, Stdio};

    struct TestDaemon {
        child: Child,
        port: u16,
        pass: String,
        _conf: tempdir::TempDirGuard,
    }

    mod tempdir {
        pub struct TempDirGuard(pub std::path::PathBuf);
        impl Drop for TempDirGuard {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    fn spawn_test_rcd() -> Option<TestDaemon> {
        // Tests need a real rclone; skip silently where it's absent (CI
        // without rclone) — the protocol was verified there separately.
        // The port is picked first because it also names the directory:
        // one per daemon, not one per process. Sharing it meant every test
        // wrote into the same rclone.conf — and the first one to finish
        // deleted it from under the others.
        let port = engine::free_port().ok()?;
        let dir = std::env::temp_dir().join(format!("monti-test-{}-{port}", std::process::id()));
        std::fs::create_dir_all(&dir).ok()?;
        let conf = dir.join("rclone.conf");
        std::fs::write(&conf, "").ok()?;
        let pass = "testpass".to_string();

        // A test must never put a Google consent page in front of whoever is
        // running it. Hiding the display is not enough: rclone opens links
        // with xdg-open, which reaches the real session over D-Bus and opens
        // the browser anyway. So PATH gets a stub that swallows the call, and
        // the session bus is taken away as well.
        let stub_dir = dir.join("nobrowser");
        std::fs::create_dir_all(&stub_dir).ok()?;
        for name in ["xdg-open", "x-www-browser", "sensible-browser", "kde-open"] {
            let stub = stub_dir.join(name);
            std::fs::write(&stub, "#!/bin/sh\nexit 0\n").ok()?;
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).ok()?;
        }

        let child = Command::new("rclone")
            .args(["rcd", &format!("--rc-addr=127.0.0.1:{port}")])
            .env("RCLONE_CONFIG", &conf)
            .env("RCLONE_RC_USER", engine::RC_USER)
            .env("RCLONE_RC_PASS", &pass)
            .env("BROWSER", "true")
            // Stub directory first, so the stubs win the lookup; the rest of
            // PATH stays so rclone itself is still found.
            .env(
                "PATH",
                format!(
                    "{}:{}",
                    stub_dir.display(),
                    std::env::var("PATH").unwrap_or_default()
                ),
            )
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("XDG_CURRENT_DESKTOP")
            .env_remove("DBUS_SESSION_BUS_ADDRESS")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        for _ in 0..50 {
            if rc_raw(port, &pass, "rc/noop", &json!({})).is_ok() {
                return Some(TestDaemon {
                    child,
                    port,
                    pass,
                    _conf: tempdir::TempDirGuard(dir),
                });
            }
            thread::sleep(Duration::from_millis(100));
        }
        None
    }

    impl Drop for TestDaemon {
        fn drop(&mut self) {
            let _ = rc_raw(self.port, &self.pass, "core/quit", &json!({}));
            thread::sleep(Duration::from_millis(200));
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    // ---------- providers, against real servers ----------
    //
    // Three of the providers Monti offers speak protocols rclone can also
    // serve — WebDAV, S3 and SFTP. So the test stands up a server on
    // localhost with the same binary the app ships, connects to it exactly
    // the way the Add-cloud dialog does, mounts it, writes a file through
    // the mount and reads it back out of the server's own directory. No
    // account, no network, and nothing simulated: the only difference from
    // Nextcloud or Backblaze is which machine answers.
    //
    // The OAuth providers cannot be reached this way — their sign-in is a
    // browser and a real account — so what is covered here is everything
    // downstream of sign-in, which is where mounting actually breaks.

    struct TestServer {
        child: Child,
        port: u16,
        data: PathBuf,
        _dir: tempdir::TempDirGuard,
    }

    impl Drop for TestServer {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    /// `rclone serve <protocol>` over a fresh directory holding one file.
    /// HOME points into that directory as well: `serve sftp` generates host
    /// keys, and they have no business landing in the home of whoever runs
    /// the tests.
    fn serve(protocol: &str, extra: &[&str]) -> Option<TestServer> {
        let dir = std::env::temp_dir().join(format!(
            "monti-serve-{}-{protocol}-{}",
            std::process::id(),
            engine::free_port().ok()?
        ));
        let data = dir.join("data");
        std::fs::create_dir_all(data.join("Docs")).ok()?;
        std::fs::write(data.join("Docs/note.txt"), b"from the server\n").ok()?;
        let port = engine::free_port().ok()?;

        let child = Command::new("rclone")
            .arg("serve")
            .arg(protocol)
            .arg("--addr")
            .arg(format!("127.0.0.1:{port}"))
            .args(extra)
            .arg(&data)
            .env("HOME", &dir)
            .env("XDG_CACHE_HOME", dir.join("cache"))
            .env("RCLONE_CONFIG", dir.join("serve.conf"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;

        for _ in 0..60 {
            if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
                return Some(TestServer {
                    child,
                    port,
                    data,
                    _dir: tempdir::TempDirGuard(dir),
                });
            }
            thread::sleep(Duration::from_millis(100));
        }
        None
    }

    /// A test that quietly does nothing is worse than no test, so every
    /// place this one gives up says why. The run still passes: a machine
    /// without FUSE cannot be asked to mount anything.
    fn skipped(kind: &str, why: &str) {
        eprintln!("  {kind}: skipped — {why}");
    }

    /// Wait for a path to turn up: a write through the mount reaches the
    /// server after the cache has flushed it, not the moment it is closed.
    fn appears(path: &Path, secs: u64) -> bool {
        for _ in 0..(secs * 10) {
            if path.exists() {
                return true;
            }
            thread::sleep(Duration::from_millis(100));
        }
        false
    }

    /// Create the remote, list it, mount it, write through it, unmount.
    /// `parameters` is what the Add-cloud dialog would have collected.
    fn provider_round_trip(kind: &str, server: &TestServer, parameters: Value) {
        let Some(d) = spawn_test_rcd() else {
            return skipped(kind, "no rclone daemon");
        };

        // Exactly the call create_remote() makes for a provider that needs
        // no browser.
        rc_raw(
            d.port,
            &d.pass,
            "config/create",
            &json!({
                "name": format!("srv_{kind}"),
                "type": kind,
                "parameters": parameters,
                "opt": { "obscure": true, "nonInteractive": true },
            }),
        )
        .unwrap_or_else(|e| panic!("{kind}: creating the remote failed: {e}"));

        let listed = rc_raw(
            d.port,
            &d.pass,
            "operations/list",
            &json!({ "fs": format!("srv_{kind}:"), "remote": "Docs" }),
        )
        .unwrap_or_else(|e| panic!("{kind}: listing failed: {e}"));
        let names = listed["list"]
            .as_array()
            .map(|l| {
                l.iter()
                    .filter_map(|f| f["Name"].as_str().map(String::from))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        assert!(
            names.iter().any(|n| n == "note.txt"),
            "{kind}: the file on the server is not in the listing: {names:?}"
        );

        // Mounting needs FUSE. Where there is none, everything above still
        // ran; say nothing and stop rather than fail for the wrong reason.
        if !Path::new("/dev/fuse").exists() {
            return skipped(kind, "no /dev/fuse");
        }
        let mount_point = server._dir.0.join("mnt");
        std::fs::create_dir_all(&mount_point).unwrap();
        let entry = engine::MountEntry {
            mount_point: mount_point.display().to_string(),
            vfs_opt: json!({}),
            excludes: vec![],
        };
        if let Err(e) = engine::mount_guarded(d.port, &d.pass, &format!("srv_{kind}:"), &entry) {
            return skipped(kind, &format!("mounting is unavailable here: {e}"));
        }

        let read_back = std::fs::read_to_string(mount_point.join("Docs/note.txt"));
        let written = std::fs::write(
            mount_point.join("Docs/through-the-mount.txt"),
            b"round trip\n",
        );
        let landed = appears(&server.data.join("Docs/through-the-mount.txt"), 20);

        let _ = rc_raw(
            d.port,
            &d.pass,
            "mount/unmount",
            &json!({ "mountPoint": entry.mount_point }),
        );
        thread::sleep(Duration::from_millis(300));

        assert_eq!(
            read_back.as_deref().ok(),
            Some("from the server\n"),
            "{kind}: reading through the mount did not give the file back"
        );
        assert!(written.is_ok(), "{kind}: writing into the mount failed");
        assert!(landed, "{kind}: what was written never reached the server");

        // The folder a drive was mounted on is left closed, so a save into
        // it while the drive is away fails instead of vanishing onto the
        // local disk.
        engine::close_mount_folder(&entry.mount_point);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&mount_point)
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o500, "{kind}: the empty mount folder was left open");
        }
    }

    /// Every provider the Add-cloud dialog offers has to be one the backend
    /// will accept. They live in different files and different languages, and
    /// the first time they disagreed the dialog said "unsupported provider"
    /// after the person had already pasted their keys in.
    /// What the Add-cloud dialog offers, read out of the markup so a
    /// provider cannot be added to the interface and missed by the tests.
    fn providers_in_dialog() -> Vec<&'static str> {
        let html = include_str!("../../src/index.html");
        let select = html
            .split_once(r#"id="add-provider""#)
            .and_then(|(_, rest)| rest.split_once("</select>"))
            .map(|(inside, _)| inside)
            .expect("the dialog should have a provider list");
        let found: Vec<&str> = select
            .split(r#"<option value=""#)
            .skip(1)
            .filter_map(|chunk| chunk.split('"').next())
            .collect();
        assert!(
            found.len() > 5,
            "the provider list did not parse: {found:?}"
        );
        found
    }

    #[test]
    fn every_provider_in_the_dialog_reaches_the_backend() {
        for provider in providers_in_dialog() {
            assert!(
                OAUTH_PROVIDERS.contains(&provider)
                    || DIALOG_PROVIDERS.contains(&provider)
                    || allowed_params(provider).is_some(),
                "the dialog offers {provider}, which create_remote() refuses"
            );
        }
    }

    /// Backblaze cannot be served on localhost, and neither can any provider
    /// that needs an account — so what is checked for all of them is the one
    /// mistake that is easy to make and invisible until someone signs in:
    /// a field name the backend does not have. rclone publishes the option
    /// names of every backend, so what Monti allows is held against that list.
    #[test]
    fn every_form_sends_option_names_rclone_knows() {
        let Some(d) = spawn_test_rcd() else {
            return skipped("forms", "no rclone daemon");
        };
        let answer = rc_raw(d.port, &d.pass, "config/providers", &json!({}))
            .expect("rclone should list its providers");
        let providers = answer["providers"]
            .as_array()
            .expect("providers should be a list");

        // The list comes from the dialog and the fields from the backend, so
        // a provider added to both is checked without anyone remembering to.
        let mut forms: Vec<(&str, &[&str])> = providers_in_dialog()
            .into_iter()
            .map(|kind| {
                let fields: &[&str] = if OAUTH_PROVIDERS.contains(&kind) {
                    // A browser provider sends only its own key, if there is one.
                    &["client_id", "client_secret"]
                } else if DIALOG_PROVIDERS.contains(&kind) {
                    // What a dialog provider sends are answers to questions,
                    // not options; the backend still has to exist.
                    &[]
                } else {
                    allowed_params(kind).expect("the other test proves this exists")
                };
                (kind, fields)
            })
            .collect();
        // s3 additionally pins env_auth off, so keys can only come from the form.
        forms.push(("s3", &["env_auth"]));

        for (kind, fields) in &forms {
            let backend = providers
                .iter()
                .find(|p| p["Name"].as_str() == Some(kind))
                .unwrap_or_else(|| panic!("rclone has no backend called {kind}"));
            let empty = Vec::new();
            let known: HashSet<&str> = backend["Options"]
                .as_array()
                .unwrap_or(&empty)
                .iter()
                .filter_map(|o| o["Name"].as_str())
                .collect();
            for field in *fields {
                assert!(
                    known.contains(field),
                    "the {kind} form sends {field}, which rclone's {kind} backend \
                     has no option for"
                );
            }
        }
    }

    #[test]
    fn webdav_drive_mounts_and_carries_files() {
        let Some(server) = serve("webdav", &[]) else {
            return skipped("webdav", "the local server did not come up");
        };
        provider_round_trip(
            "webdav",
            &server,
            json!({
                "url": format!("http://127.0.0.1:{}", server.port),
                "vendor": "other",
            }),
        );
    }

    #[test]
    fn s3_drive_mounts_and_carries_files() {
        let Some(server) = serve("s3", &["--auth-key", "TESTKEY,TESTSECRET"]) else {
            return skipped("s3", "the local server did not come up");
        };
        provider_round_trip(
            "s3",
            &server,
            json!({
                "provider": "Other",
                "access_key_id": "TESTKEY",
                "secret_access_key": "TESTSECRET",
                "endpoint": format!("http://127.0.0.1:{}", server.port),
                "env_auth": "false",
            }),
        );
    }

    #[test]
    fn sftp_drive_mounts_and_carries_files() {
        let Some(server) = serve("sftp", &["--user", "tester", "--pass", "secret"]) else {
            return skipped("sftp", "the local server did not come up");
        };
        provider_round_trip(
            "sftp",
            &server,
            json!({
                "host": "127.0.0.1",
                "port": server.port.to_string(),
                "user": "tester",
                "pass": "secret",
            }),
        );
    }

    /// Every way of making a drive has to take its section back out if it
    /// fails. There are three — a form, a browser, a dialog — and the one
    /// that forgot left a broken Storj drive in the list that survived a
    /// restart. The rule is checked where it can be checked: in the source,
    /// so a fourth way cannot be added without it.
    #[test]
    fn every_way_of_making_a_drive_cleans_up_after_itself() {
        let source = include_str!("lib.rs");
        let code = source
            .split_once("\nmod tests {")
            .map(|(before, _)| before)
            .unwrap_or(source);
        let mut checked = 0;
        for (at, _) in code.match_indices("\"config/create\"") {
            let after: String = code[at..].lines().take(16).collect::<Vec<_>>().join("\n");
            assert!(
                after.contains("\"config/delete\""),
                "a drive is created here without removing it if that fails:\n{}",
                &code[at.saturating_sub(400)..at + 200]
            );
            checked += 1;
        }
        assert!(
            checked >= 3,
            "only {checked} ways of creating a drive found"
        );
    }

    /// Some backends do their sign-in while the section is being written
    /// rather than when the drive is first used: Storj turns a satellite,
    /// key and passphrase into an access grant right there. rclone writes
    /// what it was given before finding out it does not work, so the drive
    /// appeared in the list underneath the error saying it had not been
    /// added — and survived a restart.
    #[test]
    fn a_provider_that_fails_while_being_written_leaves_nothing_behind() {
        let Some(d) = spawn_test_rcd() else {
            return skipped("write", "no rclone daemon");
        };
        // A satellite on a port nothing listens on: refused at once, and no
        // request leaves this machine.
        let refused = write_section(
            d.port,
            &d.pass,
            "srv_half",
            "storj",
            json!({
                "provider": "new",
                "satellite_address": "127.0.0.1:1",
                "api_key": "not-a-key",
                "passphrase": "not-a-passphrase",
            }),
        )
        .expect_err("a satellite that cannot be reached cannot grant access");
        assert!(!refused.is_empty());

        let dump = rc_raw(d.port, &d.pass, "config/dump", &json!({})).unwrap();
        assert!(
            dump.get("srv_half").is_none(),
            "the half-written drive stayed in the config: {dump}"
        );
    }

    /// A drive whose password is refused must not be left in the list. It
    /// was: writing the config file checks nothing, so the drive looked
    /// added and failed minutes later at Mount, where the dialog that knew
    /// which field was wrong is long gone.
    #[test]
    fn a_drive_that_cannot_sign_in_is_never_added() {
        let Some(server) = serve("webdav", &["--user", "tester", "--pass", "secret"]) else {
            return skipped("verify", "the local server did not come up");
        };
        let Some(d) = spawn_test_rcd() else {
            return skipped("verify", "no rclone daemon");
        };
        let create = |pass: &str| {
            rc_raw(
                d.port,
                &d.pass,
                "config/create",
                &json!({
                    "name": "srv_new",
                    "type": "webdav",
                    "parameters": {
                        "url": format!("http://127.0.0.1:{}", server.port),
                        "vendor": "other", "user": "tester", "pass": pass,
                    },
                    "opt": { "obscure": true, "nonInteractive": true },
                }),
            )
            .expect("writing the config always works — that is the problem")
        };
        let exists = || {
            rc_raw(d.port, &d.pass, "config/dump", &json!({}))
                .map(|dump| dump.get("srv_new").is_some())
                .unwrap_or(false)
        };

        create("wrong");
        let refused = verify_or_undo(d.port, &d.pass, "srv_new", "webdav")
            .expect_err("a password the server refuses must not pass");
        assert!(!refused.is_empty());
        assert!(
            !exists(),
            "the drive stayed in the list after being refused"
        );

        create("secret");
        verify_or_undo(d.port, &d.pass, "srv_new", "webdav")
            .expect("the right password should pass");
        assert!(exists(), "a working drive was thrown away");

        // S3 keys are routinely scoped to one bucket, so a root listing
        // proves nothing there — that provider must be left alone.
        assert!(!VERIFY_ON_CREATE.contains(&"s3") && !VERIFY_ON_CREATE.contains(&"crypt"));
    }

    /// A password that stopped working has to be fixable without deleting
    /// the drive — deleting it also throws away the mount folder, the hidden
    /// folders and the cache. And a second wrong password must leave the
    /// drive exactly as it was: the fix must not be able to break it.
    #[test]
    fn a_password_can_be_replaced_and_a_wrong_one_rolls_back() {
        let Some(server) = serve("webdav", &["--user", "tester", "--pass", "secret"]) else {
            return skipped("credentials", "the local server did not come up");
        };
        let Some(d) = spawn_test_rcd() else {
            return skipped("credentials", "no rclone daemon");
        };
        let url = format!("http://127.0.0.1:{}", server.port);
        let list = || {
            rc_raw(
                d.port,
                &d.pass,
                "operations/list",
                &json!({ "fs": "srv_creds:", "remote": "Docs" }),
            )
        };
        let params = |pass: &str| HashMap::from([("pass".to_string(), pass.to_string())]);

        rc_raw(
            d.port,
            &d.pass,
            "config/create",
            &json!({
                "name": "srv_creds",
                "type": "webdav",
                "parameters": { "url": url, "vendor": "other", "user": "tester", "pass": "wrong" },
                "opt": { "obscure": true, "nonInteractive": true },
            }),
        )
        .expect("creating the remote should work — it is the sign-in that fails");
        assert!(list().is_err(), "the wrong password was accepted");

        apply_credentials(d.port, &d.pass, "srv_creds", params("secret"))
            .expect("the right password should be taken");
        assert!(list().is_ok(), "the drive did not start working again");

        // The one that matters: a typo must not cost the drive.
        let refused = apply_credentials(d.port, &d.pass, "srv_creds", params("nonsense"))
            .expect_err("a wrong password should be refused");
        assert!(!refused.is_empty());
        assert!(
            list().is_ok(),
            "a refused password was left in place: the drive is broken now"
        );

        // Secrets stay on this side of the wall; the address does not.
        let public = public_params("webdav");
        assert!(public.contains(&"url") && !public.contains(&"pass"));

        // An encrypted drive is not offered this at all, and must refuse it
        // if it ever is: there the password is the key, and a new one does
        // not unlock what the old one locked.
        rc_raw(
            d.port,
            &d.pass,
            "config/create",
            &json!({
                "name": "srv_vault",
                "type": "crypt",
                "parameters": { "remote": "srv_creds:vault", "password": "opensesame" },
                "opt": { "obscure": true, "nonInteractive": true },
            }),
        )
        .expect("the encrypted drive should be created");
        let refused = apply_credentials(
            d.port,
            &d.pass,
            "srv_vault",
            HashMap::from([("password".to_string(), "something else".to_string())]),
        )
        .expect_err("an encrypted drive's password must not be replaceable");
        assert!(refused.contains("encrypted"), "{refused}");
        assert!(public_params("crypt").is_empty());
    }

    /// Taken off a real Google key left in Testing. The sign-in was made on
    /// 04.12.2026 at 11:23:42; a week later, at 10:40:56, Google answered a
    /// refresh with 2564 seconds instead of the usual hour — just enough to
    /// reach 11:23:40, seven days to the second after the consent. The next
    /// refresh was refused with invalid_grant and the drive stopped.
    ///
    /// That short token is the one honest warning there is, so it must be
    /// read as a deadline — and an ordinary hour must not be.
    #[test]
    fn a_trimmed_access_token_gives_away_the_end_of_the_sign_in() {
        let conf = |ttl: &str, expiry: &str| {
            json!({
                "type": "drive",
                "token": format!(
                    r#"{{"access_token":"x","token_type":"Bearer","refresh_token":"y",
                        "expiry":"{expiry}","expires_in":{ttl}}}"#
                ),
            })
        };
        assert_eq!(
            grant_ends(&conf("2564", "2026-12-11T11:23:40.347599655+02:00")).as_deref(),
            Some("2026-12-11T11:23:40.347599655+02:00"),
            "a token cut short ends with the window the whole sign-in has"
        );
        assert_eq!(
            grant_ends(&conf("3599", "2026-12-11T12:23:40+02:00")),
            None,
            "an ordinary hour says nothing about the sign-in behind it"
        );
        assert_eq!(
            grant_ends(&conf("0", "2026-12-11T11:23:40+02:00")),
            None,
            "nor does a token that is already dead"
        );
        assert_eq!(
            grant_ends(&json!({ "type": "sftp", "user": "someone" })),
            None,
            "a drive with no token at all has no deadline to report"
        );
    }

    /// The list a real personal OneDrive returned on 19.11.2026: five
    /// pieces of Microsoft's own plumbing and one actual drive, which came
    /// last — and whose id was also listed under a plumbing name. Taking
    /// the list at face value is what made that account unconnectable.
    #[test]
    fn the_real_drive_is_told_apart_from_microsofts_plumbing() {
        let examples = json!([
            { "Value": "b!7ck1KU", "Help": "2974e5ed-d5e3-4e02-ab10-ae3d0d18680d (personal)" },
            { "Value": "C017CF2BB4D61F72", "Help": "Bundles_b896e2bb7ca3447691823a44c4ad6ad7 (personal)" },
            { "Value": "b!jgjMJY", "Help": "ODCMetadataArchive (personal)" },
            { "Value": "b!GkylFH", "Help": "C022FB8E-9907-45F9-BF47-A403283F090E (personal)" },
            { "Value": "b!uNQkCy", "Help": "AEEE102E-CFF8-4E2A-89C6-03841FF83500 (personal)" },
            { "Value": "C017CF2BB4D61F72", "Help": "OneDrive (personal)" },
        ]);
        let (named, plumbing) = rank_drives(&examples, &HashSet::new());
        assert_eq!(
            named.iter().map(|d| d.value.as_str()).collect::<Vec<_>>(),
            vec!["C017CF2BB4D61F72"],
            "the one drive a person would recognize is the one to try first"
        );
        assert_eq!(
            named[0].label, "OneDrive (personal)",
            "the better of the two names for the same id wins"
        );
        assert_eq!(
            plumbing.len(),
            4,
            "the rest are kept, just not first: {plumbing:?}"
        );

        // A drive already refused is not offered again.
        let tried = HashSet::from(["C017CF2BB4D61F72".to_string()]);
        let (named, plumbing) = rank_drives(&examples, &tried);
        assert!(named.is_empty());
        assert_eq!(plumbing.len(), 4);

        // A work account's libraries are all real names — nothing to filter.
        let work = json!([
            { "Value": "w1", "Help": "Documents (business)" },
            { "Value": "w2", "Help": "Shared Documents (documentLibrary)" },
        ]);
        let (named, plumbing) = rank_drives(&work, &HashSet::new());
        assert_eq!(
            named.len(),
            2,
            "a work account's choice belongs to the person"
        );
        assert!(plumbing.is_empty());
    }

    /// Jottacloud's sign-in is a dialog, and two of its questions have no
    /// answer that can be guessed: which kind of account, and a personal
    /// token. Both come from the form, and the proof they arrive is that
    /// rclone gets as far as trying to trade the token in — a machine that
    /// ignored them would still be asking the first question.
    #[test]
    fn the_dialog_is_answered_with_what_the_form_collected() {
        let Some(d) = spawn_test_rcd() else {
            return skipped("jottacloud", "no rclone daemon");
        };
        let auth = AuthState(Mutex::new(Some(AuthClaim { flow: 1, jobid: 0 })));
        let answers = HashMap::from([
            ("config_type", "standard".to_string()),
            ("config_login_token", "not-a-real-token".to_string()),
        ]);
        let refused = drive_state_machine(
            d.port,
            &d.pass,
            &auth,
            1,
            "config/create",
            "jt",
            Some("jottacloud"),
            &json!({}),
            &answers,
            &|_| None,
        )
        .expect_err("a made-up token cannot be traded for a session");
        assert!(
            refused.contains("oauth token"),
            "the dialog did not reach the token step: {refused}"
        );
    }

    #[test]
    fn state_machine_completes_for_questionless_backend() {
        let Some(d) = spawn_test_rcd() else { return };
        let auth = AuthState(Mutex::new(Some(AuthClaim { flow: 1, jobid: 0 })));
        let r = drive_state_machine(
            d.port,
            &d.pass,
            &auth,
            1,
            "config/create",
            "tlocal",
            Some("local"),
            &json!({}),
            &HashMap::new(),
            &|_| None,
        );
        assert_eq!(r, Ok(()));
        let dump = rc_raw(d.port, &d.pass, "config/dump", &json!({})).unwrap();
        assert!(dump.get("tlocal").is_some(), "remote not created: {dump}");
    }

    #[test]
    fn state_machine_cancel_unblocks_oauth_wait() {
        let Some(d) = spawn_test_rcd() else { return };
        let auth =
            std::sync::Arc::new(AuthState(Mutex::new(Some(AuthClaim { flow: 1, jobid: 0 }))));
        let (port, pass) = (d.port, d.pass.clone());
        let auth2 = std::sync::Arc::clone(&auth);
        let flow = thread::spawn(move || {
            drive_state_machine(
                port,
                &pass,
                &auth2,
                1,
                "config/create",
                "tdrive",
                Some("drive"),
                &json!({}),
                &HashMap::new(),
                &|_| None,
            )
        });
        // Give the machine time to reach the browser-wait step, then cancel.
        thread::sleep(Duration::from_secs(4));
        auth.0.lock().unwrap().take();
        let cancelled_at = std::time::Instant::now();
        let r = flow.join().unwrap();

        // What must hold is that the wait ends at once. Whether the cancel
        // wins the race is not ours to decide: with no browser to answer it,
        // rclone's own auth server sometimes fails the step first (its
        // listener is shared between steps, so a late callback lands on the
        // next step and the state does not match). Both are correct
        // endings; hanging until the five-minute deadline is not, and that
        // is what a broken cancel looks like.
        assert!(
            cancelled_at.elapsed() < Duration::from_secs(60),
            "cancel did not unblock the wait: took {:?}",
            cancelled_at.elapsed()
        );
        assert!(r.is_err(), "authorization cannot succeed without a browser");
        let err = r.unwrap_err();
        assert!(
            !err.contains("timed out"),
            "flow ran to the deadline instead of stopping: {err}"
        );
        // Clean the half-written section like create_remote's error path does.
        let _ = rc_raw(
            d.port,
            &d.pass,
            "config/delete",
            &json!({ "name": "tdrive" }),
        );
        let dump = rc_raw(d.port, &d.pass, "config/dump", &json!({})).unwrap();
        assert!(dump.get("tdrive").is_none());
    }
}
