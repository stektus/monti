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
    /// Written for somebody else's machine rather than this one: the paths
    /// are `%h/…`, which systemd expands to the home directory of whoever
    /// runs the unit, so the file needs no editing on arrival.
    pub portable: bool,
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

/// The same, for a path in a unit written for another machine, where a
/// leading `%h` has to reach systemd as a specifier instead of as two
/// percent signs. Everything after it is escaped as usual.
fn exec_path(arg: &str, portable: bool) -> String {
    match portable.then(|| arg.strip_prefix("%h")).flatten() {
        Some(rest) => {
            let tail = exec_word(rest);
            // exec_word quotes a word with a space in it; the quote has to
            // open before the specifier, not after it.
            match tail.strip_prefix('"') {
                Some(inner) => format!("\"%h{inner}"),
                None => format!("%h{tail}"),
            }
        }
        None => exec_word(arg),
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
        .map(|a| exec_path(&a, spec.portable))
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
    text.push_str(if spec.portable {
        // Written for a machine Monti has never seen: nothing here will
        // ever rewrite it, and saying otherwise would be a promise made on
        // somebody else's computer.
        "# Written on another computer and meant to be copied. Monti does not\n\
         # manage this file: edit it as you like.\n\n"
    } else {
        "# Monti rewrites this file when the drive's settings change, and deletes\n\
         # it when \"mount at login\" is turned off. To keep your own version, copy\n\
         # it under another name — Monti only ever touches files that start with\n\
         # the line above.\n\n"
    });
    text.push_str("[Unit]\n");
    text.push_str(&unit_text_escape(&format!(
        "Description=Monti: mount {} at {}\n",
        spec.drive,
        // A line a person reads, so the home directory is written the way
        // people write it rather than the way systemd spells it.
        spec.mount_point.replacen("%h", "~", 1)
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
            exec_path(&spec.mount_point, spec.portable)
        ));
    }
    text.push_str(&format!("ExecStart={exec}\n"));
    if let Some(fuser) = &spec.fusermount {
        text.push_str(&format!(
            "ExecStopPost=-{} -uz {}\n",
            exec_word(&fuser.display().to_string()),
            exec_path(&spec.mount_point, spec.portable)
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

/// One argument as a shell would need it, for the line a person pastes
/// into a terminal. Single quotes, because inside them a shell interprets
/// nothing at all; a quote of its own is the one thing that has to be
/// built out of pieces.
fn shell_word(arg: &str) -> String {
    if !arg.is_empty()
        && arg
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./:=~+@,".contains(c))
    {
        return arg.to_string();
    }
    format!("'{}'", arg.replace('\'', "'\\''"))
}

/// One argument of that command when it may start at the home directory.
///
/// A shell expands `~` only where nothing quotes it, so a folder with a
/// space in it cannot use the tilde at all — there the home directory has
/// to arrive as `"$HOME/…"`, which does expand inside double quotes.
fn shell_arg(arg: &str) -> String {
    let Some(rest) = arg.strip_prefix("%h") else {
        return shell_word(arg);
    };
    let plain = format!("~{rest}");
    if shell_word(&plain) == plain {
        return plain;
    }
    let escaped: String = rest
        .chars()
        .flat_map(|c| {
            let slash = matches!(c, '"' | '\\' | '$' | '`').then_some('\\');
            slash.into_iter().chain(std::iter::once(c))
        })
        .collect();
    format!("\"$HOME{escaped}\"")
}

/// Everything somebody needs to put this drive on another machine: what to
/// do about the sign-in, the unit file, and the same mount as one command
/// for a machine without systemd.
///
/// The sign-in is the part that cannot be exported, and the part people get
/// wrong. rclone keeps tokens and passwords in its config in the clear, so
/// the honest instruction is how to move that file safely, or how to not
/// move it at all — and it is written here rather than left to a forum
/// thread found an hour later.
pub fn export_text(spec: &Spec) -> String {
    let unit = unit_name(&spec.drive);
    let home_path = |p: &str| p.replacen("%h", "~", 1);
    let command = std::iter::once(spec.rclone.display().to_string())
        .chain(mount_args(spec))
        .map(|a| shell_arg(&a))
        .collect::<Vec<_>>()
        .join(" ");
    let drive = &spec.drive;
    let point = home_path(&spec.mount_point);
    let mut out = String::new();
    out.push_str(&format!(
        "# \"{drive}\" on another machine — written by Monti {}\n\
         #\n\
         # Nothing in this text is a secret. The sign-in is not in it, and step 1\n\
         # is how that gets there.\n\
         #\n\
         # 1. The sign-in. On that machine run\n\
         #\n\
         #        rclone config\n\
         #\n\
         #    and add the drive under the same name, \"{drive}\". A provider that\n\
         #    signs in through a browser asks \"Use web browser to automatically\n\
         #    authenticate?\" — answer n on a server, and rclone prints an\n\
         #    `rclone authorize` command to run on a machine that has a browser;\n\
         #    paste its answer back.\n\
         #\n\
         #    Or copy ~/.config/rclone/rclone.conf from this computer over ssh\n\
         #    (scp, or rsync -e ssh) and chmod 600 it there. That file holds\n\
         #    tokens and passwords in the clear: never paste it into a chat, an\n\
         #    issue or a pastebin.\n\
         #\n\
         # 2. rclone itself. The unit below says\n\
         #\n\
         #        {}\n\
         #\n\
         #    which is where most distributions put it; `which rclone` on that\n\
         #    machine says where yours is.\n\
         #\n\
         # 3. Save everything below this block as\n\
         #\n\
         #        ~/.config/systemd/user/{unit}\n\
         #\n\
         #    then\n\
         #\n\
         #        systemctl --user daemon-reload\n\
         #        systemctl --user enable --now {unit}\n\
         #\n\
         # 4. A server has nobody logging in, and a user service stops when its\n\
         #    last session ends. So the mount survives a logout and comes up at\n\
         #    boot:\n\
         #\n\
         #        loginctl enable-linger \"$USER\"\n\
         #\n\
         # 5. Afterwards:\n\
         #\n\
         #        systemctl --user status {unit}\n\
         #        journalctl --user -u {unit} -f\n\
         #\n\
         # The folder there will be\n\
         #\n\
         #        {point}\n\
         #\n\
         # and %h in the unit is the home directory of whoever runs it, so\n\
         # nothing below needs editing by hand.\n\n",
        spec.app_version,
        spec.rclone.display(),
    ));
    out.push_str(&unit_text(spec));
    out.push_str(&format!(
        "\n# Without systemd — the same mount, one command, which stops when the\n\
         # terminal does:\n\
         #\n\
         #     {command}\n"
    ));
    out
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
            portable: false,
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

    fn portable_spec() -> Spec {
        let mut s = spec();
        s.portable = true;
        s.rclone = PathBuf::from("/usr/bin/rclone");
        s.config = PathBuf::from("%h/.config/rclone/rclone.conf");
        s.cache_dir = PathBuf::from("%h/.cache/rclone");
        s.mount_point = "%h/CloudDrives/GoogleDrive".into();
        s
    }

    /// The whole value of the export: the file arrives needing no edits,
    /// because systemd fills the home directory in. Doubling the percent
    /// sign here — right for every other `%` in the file — would turn the
    /// specifier into the literal text "%h".
    #[test]
    fn a_unit_for_another_machine_keeps_its_home_specifier() {
        let text = unit_text(&portable_spec());
        let exec = text
            .lines()
            .find(|l| l.starts_with("ExecStart="))
            .expect("ExecStart");
        assert!(exec.contains("%h/CloudDrives/GoogleDrive"));
        assert!(exec.contains("--config %h/.config/rclone/rclone.conf"));
        assert!(!text.contains("%%h"));
        // The line a person reads says it the way a person would.
        assert!(text.contains("Description=Monti: mount GoogleDrive at ~/CloudDrives/GoogleDrive"));
        // And nothing claims Monti looks after a file on another machine.
        assert!(text.contains("Monti does not"));
    }

    /// A space still has to survive, and the quote has to open before the
    /// specifier — `"%h/My Drive"`, not `%h"/My Drive"`.
    #[test]
    fn a_space_in_a_portable_path_quotes_the_whole_word() {
        let mut s = portable_spec();
        s.mount_point = "%h/Cloud Drives/Work".into();
        let exec = unit_text(&s)
            .lines()
            .find(|l| l.starts_with("ExecStart="))
            .expect("ExecStart")
            .to_string();
        assert!(exec.contains("\"%h/Cloud Drives/Work\""));
    }

    /// The export is a thing somebody follows step by step on a machine
    /// they are logged into over ssh. Each step has to be there.
    #[test]
    fn the_export_says_how_to_get_the_sign_in_there_too() {
        let text = export_text(&portable_spec());
        assert!(text.contains("rclone config"));
        assert!(text.contains("rclone authorize"));
        // The one thing people get wrong, said plainly.
        assert!(text.contains("never paste it into a chat"));
        assert!(text.contains("~/.config/systemd/user/monti-GoogleDrive.service"));
        assert!(text.contains("systemctl --user enable --now monti-GoogleDrive.service"));
        assert!(text.contains("loginctl enable-linger"));
        assert!(text.contains("journalctl --user -u monti-GoogleDrive.service -f"));
        // The unit itself, and the same mount for a machine without systemd.
        assert!(text.contains("[Service]"));
        assert!(text.contains("/usr/bin/rclone mount GoogleDrive: ~/CloudDrives/GoogleDrive"));
    }

    /// A shell is not systemd: the quoting is its own, and a drive name
    /// with a space must not become two arguments.
    #[test]
    fn the_one_line_command_quotes_for_a_shell() {
        let mut s = portable_spec();
        s.drive = "Work Drive".into();
        s.fs = "Work Drive:".into();
        s.mount_point = "%h/CloudDrives/Work Drive".into();
        let text = export_text(&s);
        assert!(text.contains("'Work Drive:' \"$HOME/CloudDrives/Work Drive\""));
        assert!(text.contains("monti-Work\\x20Drive.service"));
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
