//! "Mount this drive at login, without Monti" — one systemd user service
//! per drive.
//!
//! Monti's own auto-mount only runs while Monti runs. That is fine for a
//! laptop whose owner opens the app, and no help at all for the thing the
//! rclone forum is full of: a drive that should simply be there after a
//! reboot, whether or not anybody started a GUI. systemd already does that
//! job, and does it better than an app could — it starts the mount at
//! login, writes its failures to the journal, and puts it back when the
//! process dies.
//!
//! So Monti writes the unit instead of inventing a second mechanism. What
//! matters is that the unit says exactly what Monti would have done itself:
//! the same rclone binary, the same config, the same cache directory, the
//! same VFS options and the same excluded folders. A unit that mounts the
//! drive with different flags is worse than no unit, because the difference
//! only shows up weeks later as "my excluded folder came back".
//!
//! Someone else's directory, like `places.rs`: Monti writes one file whose
//! name it owns, recognizes it by the marker on its first line, and never
//! touches a file it did not write.

use std::path::{Path, PathBuf};

use serde_json::Value;

/// First line of every unit Monti writes. The version is informative; the
/// prefix is what identifies the file as ours.
pub const MARKER: &str = "# Written by Monti";

/// `~/.config/systemd/user`, where a user service belongs.
pub fn unit_dir(config_dir: &Path) -> PathBuf {
    config_dir.join("systemd").join("user")
}

/// Every unit Monti writes starts with this, which is how the whole set is
/// found again without reading someone else's files.
pub const UNIT_PREFIX: &str = "monti-";

/// `monti-<drive>.service`.
///
/// systemd reads `@` as the separator of a template instance and refuses a
/// name with a space or a `+` in it — all three are legal in an rclone
/// remote name. Every byte outside what systemd allows is written as the
/// `\xNN` escape systemd itself understands, the same scheme
/// `systemd-escape` uses, so the drive called "Work Drive" gets a unit
/// called `monti-Work\x20Drive.service` rather than a name systemd rejects
/// or, worse, reads as something else.
pub fn unit_name(drive: &str) -> String {
    let mut out = String::from(UNIT_PREFIX);
    for b in drive.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-' | b':' => {
                out.push(*b as char)
            }
            _ => out.push_str(&format!("\\x{b:02x}")),
        }
    }
    out.push_str(".service");
    out
}

/// Whether this file is one Monti wrote. Only the marker counts: a unit a
/// person wrote by hand that happens to have our name is theirs, and Monti
/// neither overwrites nor deletes it.
pub fn is_ours(text: &str) -> bool {
    text.lines().next().is_some_and(|l| l.starts_with(MARKER))
}

/// Which drive a unit of ours was written for, read back from its own
/// second line.
///
/// The file name cannot answer this: a name with a space in it is escaped
/// on the way in, and guessing the way back from `monti-Work\x20Drive`
/// would be a second escaping scheme to keep in step with the first.
pub fn drive_of(text: &str) -> Option<String> {
    text.lines()
        .take(4)
        .find_map(|l| l.strip_prefix("# monti-drive: "))
        .map(|d| d.replace("%%", "%").trim().to_string())
        .filter(|d| !d.is_empty())
}

/// Everything the unit needs to say. Gathered by the caller, which is the
/// only part that knows about the app; the text below is pure, so the one
/// thing worth testing — that the flags match the mount Monti makes — can
/// be tested.
pub struct Spec {
    /// The drive as the person named it ("GoogleDrive").
    pub drive: String,
    /// The drive as rclone wants it on a command line ("GoogleDrive:").
    pub fs: String,
    pub mount_point: String,
    pub rclone: PathBuf,
    pub config: PathBuf,
    pub cache_dir: PathBuf,
    /// The same object the engine is handed for an ordinary mount.
    pub vfs_opt: Value,
    /// Folders left out, as paths under the drive root.
    pub excludes: Vec<String>,
    /// Absolute path of `fusermount3`/`fusermount`, when one was found.
    pub fusermount: Option<PathBuf>,
    /// Absolute path of `mkdir`, when one was found.
    pub mkdir: Option<PathBuf>,
    pub app_version: String,
}

/// The rclone arguments, after the binary itself.
///
/// Two flags are here because rclone's own documentation asks for them:
/// systemd units run without `HOME`, so `--config` and `--cache-dir` are
/// given as absolute paths rather than left to tilde expansion that will
/// not happen. The rest is the translation of the VFS options the engine
/// gets over its API into the flags the command line takes.
pub fn mount_args(spec: &Spec) -> Vec<String> {
    let mut args = vec![
        "mount".to_string(),
        spec.fs.clone(),
        spec.mount_point.clone(),
        "--config".to_string(),
        spec.config.display().to_string(),
        "--cache-dir".to_string(),
        spec.cache_dir.display().to_string(),
    ];
    let opt = |key: &str| spec.vfs_opt.get(key);
    // CacheMode is a number over the API and a word on the command line.
    // Monti always mounts with "full"; the others are spelled out anyway so
    // that a drive mounted differently one day does not get a unit that
    // quietly caches more than it was asked to.
    let mode = match opt("CacheMode").and_then(Value::as_i64).unwrap_or(3) {
        0 => "off",
        1 => "minimal",
        2 => "writes",
        _ => "full",
    };
    args.push("--vfs-cache-mode".into());
    args.push(mode.into());
    for (key, flag) in [
        ("CacheMaxSize", "--vfs-cache-max-size"),
        ("CacheMaxAge", "--vfs-cache-max-age"),
        ("DirCacheTime", "--dir-cache-time"),
    ] {
        if let Some(value) = opt(key).and_then(Value::as_str) {
            if !value.trim().is_empty() {
                args.push(flag.into());
                args.push(value.trim().into());
            }
        }
    }
    if opt("ReadOnly").and_then(Value::as_bool) == Some(true) {
        args.push("--read-only".into());
    }
    for rule in crate::engine::exclude_rules(&spec.excludes) {
        args.push("--exclude".into());
        args.push(rule);
    }
    args
}

/// One argument as a systemd `ExecStart=` word.
///
/// Two traps, both of which turn a working mount into a silent one:
/// `ExecStart` splits on spaces unless the word is quoted, and systemd
/// reads `%` as the start of a specifier — a folder called "100% backup"
/// would reach rclone with the `%` eaten or replaced by a hostname.
fn exec_word(arg: &str) -> String {
    let escaped: String = arg
        .chars()
        .map(|c| match c {
            '\\' => "\\\\".to_string(),
            '"' => "\\\"".to_string(),
            '%' => "%%".to_string(),
            c => c.to_string(),
        })
        .collect();
    if arg.is_empty() || arg.chars().any(char::is_whitespace) {
        format!("\"{escaped}\"")
    } else {
        escaped
    }
}

/// `%` is a specifier anywhere in a unit file, not only in ExecStart.
fn unit_text_escape(text: &str) -> String {
    text.replace('%', "%%")
}

/// The whole unit file.
///
/// `Type=notify` is not decoration: rclone sends `READY=1` once the
/// mountpoint is actually usable (measured with rclone 1.76.0 against a
/// listening socket), so anything ordered after this unit sees the files
/// instead of an empty folder. rclone also unmounts itself on SIGTERM, so
/// there is no `ExecStop`; `ExecStopPost` only cleans up after the case
/// where that did not happen — a killed process leaves the kernel holding a
/// mountpoint that answers "Transport endpoint is not connected", which is
/// the single most reported rclone fault there is.
pub fn unit_text(spec: &Spec) -> String {
    let args = mount_args(spec);
    let exec = std::iter::once(spec.rclone.display().to_string())
        .chain(args)
        .map(|a| exec_word(&a))
        .collect::<Vec<_>>()
        .join(" ");
    let mut text = String::new();
    text.push_str(&format!(
        "{MARKER} {} — \"mount at login\" for one drive.\n",
        spec.app_version
    ));
    text.push_str(&unit_text_escape(&format!(
        "# monti-drive: {}\n",
        spec.drive
    )));
    text.push_str(
        "# Monti rewrites this file when the drive's settings change, and deletes\n\
         # it when \"mount at login\" is turned off. To keep your own version, copy\n\
         # it under another name — Monti only ever touches files that start with\n\
         # the line above.\n\n",
    );
    text.push_str("[Unit]\n");
    text.push_str(&unit_text_escape(&format!(
        "Description=Monti: mount {} at {}\n",
        spec.drive, spec.mount_point
    )));
    text.push_str("Documentation=https://stektus.github.io/monti/\n");
    // A user manager has no network target to wait for, so ordering against
    // one would be a comment pretending to be a dependency. rclone does not
    // need the network to mount: it serves the folder and reaches the cloud
    // when the cloud is reachable. What a lost network really costs is a
    // failed start, and that is what RestartSec is for.
    text.push_str("\n[Service]\n");
    text.push_str("Type=notify\n");
    // rclone will not mount into a folder that is not there — measured:
    // "failed to mount FUSE fs: cannot open … no such file or directory".
    // The folder is empty while the drive is unmounted, and an empty folder
    // is exactly what a tidy-up removes; the drive would then stop coming
    // back after a reboot for a reason nobody could see. Allowed to fail,
    // because the folder being there already is the normal case.
    if let Some(mkdir) = &spec.mkdir {
        text.push_str(&format!(
            "ExecStartPre=-{} -p {}\n",
            exec_word(&mkdir.display().to_string()),
            exec_word(&spec.mount_point)
        ));
    }
    text.push_str(&format!("ExecStart={exec}\n"));
    if let Some(fuser) = &spec.fusermount {
        text.push_str(&format!(
            "ExecStopPost=-{} -uz {}\n",
            exec_word(&fuser.display().to_string()),
            exec_word(&spec.mount_point)
        ));
    }
    // rclone traps SIGTERM, unmounts, and exits 143 rather than letting the
    // signal kill it. systemd reads that as an ordinary non-zero exit, so
    // without this line every deliberate stop left the service sitting in
    // "failed" — measured, not guessed, with systemd 258 and rclone 1.76.0.
    // 143 is not one of rclone's own exit codes (it documents 1-10), so
    // nothing real is being hidden here.
    text.push_str("SuccessExitStatus=143\n");
    text.push_str("Restart=on-failure\nRestartSec=10\n");
    text.push_str("\n[Install]\nWantedBy=default.target\n");
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn spec() -> Spec {
        Spec {
            drive: "GoogleDrive".into(),
            fs: "GoogleDrive:".into(),
            mount_point: "/home/me/CloudDrives/GoogleDrive".into(),
            rclone: PathBuf::from("/home/me/.local/share/io.github.stektus.monti/bin/rclone"),
            config: PathBuf::from("/home/me/.config/rclone/rclone.conf"),
            cache_dir: PathBuf::from("/home/me/.cache/rclone"),
            vfs_opt: json!({ "CacheMode": 3, "CacheMaxSize": "20G", "DirCacheTime": "1h" }),
            excludes: vec![],
            fusermount: Some(PathBuf::from("/usr/bin/fusermount3")),
            mkdir: Some(PathBuf::from("/usr/bin/mkdir")),
            app_version: "0.9.21".into(),
        }
    }

    /// The whole point of the module: the unit mounts the drive the way
    /// Monti mounts it. A flag dropped here is a drive that behaves one way
    /// while the app is open and another way after a reboot.
    #[test]
    fn the_unit_mounts_the_drive_with_the_same_options_monti_uses() {
        let args = mount_args(&spec()).join(" ");
        assert!(args.starts_with("mount GoogleDrive: /home/me/CloudDrives/GoogleDrive"));
        assert!(args.contains("--config /home/me/.config/rclone/rclone.conf"));
        assert!(args.contains("--cache-dir /home/me/.cache/rclone"));
        assert!(args.contains("--vfs-cache-mode full"));
        assert!(args.contains("--vfs-cache-max-size 20G"));
        assert!(args.contains("--dir-cache-time 1h"));
        assert!(!args.contains("--read-only"));
    }

    #[test]
    fn read_only_and_excluded_folders_reach_the_unit() {
        let mut s = spec();
        s.vfs_opt = json!({ "CacheMode": 3, "ReadOnly": true, "CacheMaxAge": "24h" });
        s.excludes = vec!["Photos/2019".into(), "Backup".into()];
        let args = mount_args(&s).join(" ");
        assert!(args.contains("--read-only"));
        assert!(args.contains("--vfs-cache-max-age 24h"));
        // The same anchored, escaped rules the engine builds for a mount.
        assert!(args.contains("--exclude /Photos/2019/**"));
        assert!(args.contains("--exclude /Backup/**"));
    }

    /// A drive name is allowed a space; a unit name is not allowed one at
    /// all, and `@` would turn the file into a template instance.
    #[test]
    fn a_drive_name_systemd_would_refuse_is_escaped_not_mangled() {
        assert_eq!(unit_name("GoogleDrive"), "monti-GoogleDrive.service");
        assert_eq!(unit_name("Work Drive"), "monti-Work\\x20Drive.service");
        assert_eq!(unit_name("box@home"), "monti-box\\x40home.service");
        // Two names that differ only in a character we escape must not end
        // up as one file.
        assert_ne!(unit_name("a b"), unit_name("a-b"));
    }

    /// systemd eats a bare `%`, and a space ends an ExecStart word.
    #[test]
    fn a_percent_or_a_space_in_a_path_survives_the_unit_file() {
        let mut s = spec();
        s.mount_point = "/home/me/100% backup".into();
        let text = unit_text(&s);
        let exec = text
            .lines()
            .find(|l| l.starts_with("ExecStart="))
            .expect("ExecStart");
        assert!(exec.contains("\"/home/me/100%% backup\""));
        // And the same path in the human-readable line, escaped too.
        assert!(text.contains("Description=Monti: mount GoogleDrive at /home/me/100%% backup"));
    }

    /// A drive stopped on purpose must not look like a drive that broke.
    #[test]
    fn a_deliberate_stop_is_not_a_failure() {
        assert!(unit_text(&spec()).contains("SuccessExitStatus=143"));
    }

    #[test]
    fn the_file_says_who_wrote_it_and_for_which_drive() {
        let text = unit_text(&spec());
        assert!(is_ours(&text));
        assert!(text.contains("# monti-drive: GoogleDrive"));
        assert!(text.contains("Type=notify"));
        assert!(text.contains("Restart=on-failure"));
        assert!(text.contains("WantedBy=default.target"));
        // Someone else's unit with our name is not ours.
        assert!(!is_ours("[Unit]\nDescription=mine\n"));
        assert_eq!(drive_of(&text).as_deref(), Some("GoogleDrive"));
        assert_eq!(drive_of("[Unit]\n"), None);
    }

    /// The drive name travels into the file and back out again unchanged,
    /// including the characters the file name itself cannot hold.
    #[test]
    fn the_drive_name_comes_back_out_of_the_file() {
        for name in ["Work Drive", "box@home", "100% backup", "a-b"] {
            let mut s = spec();
            s.drive = name.into();
            assert_eq!(drive_of(&unit_text(&s)).as_deref(), Some(name));
        }
    }

    /// A folder that is not there is the one way a unit written today
    /// quietly stops working next month.
    #[test]
    fn the_mount_folder_is_made_before_the_mount() {
        let text = unit_text(&spec());
        assert!(text.contains("ExecStartPre=-/usr/bin/mkdir -p /home/me/CloudDrives/GoogleDrive"));
        let mut s = spec();
        s.mkdir = None;
        assert!(!unit_text(&s).contains("ExecStartPre"));
    }

    /// The corpse-mount cleanup is best-effort on purpose: `-` tells
    /// systemd to ignore a non-zero exit, which is the normal case when
    /// rclone unmounted itself properly.
    #[test]
    fn the_dead_mount_cleanup_is_allowed_to_fail() {
        let text = unit_text(&spec());
        assert!(text
            .contains("ExecStopPost=-/usr/bin/fusermount3 -uz /home/me/CloudDrives/GoogleDrive"));
        let mut s = spec();
        s.fusermount = None;
        assert!(!unit_text(&s).contains("ExecStopPost"));
    }
}
