// Watch a synced folder and say when something under it changed, so a pair
// can sync on events instead of on a clock.
//
// This is the oldest open wish in rclone's tracker (issue #249, open since
// 2015) and nobody has answered it: rclone has no event source of its own and
// the official GUI looks at the folder once a minute. A desktop program is
// the right place for the answer, because the kernel already knows.
//
// What this module does NOT do is decide anything about syncing. It reports
// "something under this folder changed" and nothing else; the window starts
// the run, exactly as it does for a scheduled one, with the first-run
// question, the deletion question and the progress line it already has.
//
// Only the local side can be watched. rclone does have ChangeNotify for
// Drive, Dropbox and OneDrive, but it is wired to the VFS of a mount and is
// reachable neither from the CLI nor from the rc API, and a sync pair has no
// mount. So the promise is the honest half: changes made on this computer
// start a sync within seconds, changes made in the cloud are still found by
// the regular check.
//
// inotify is used directly through libc, which is already a dependency. The
// crate that wraps it would bring five more, and the job here is narrow: we
// never need to know *which* file changed, only that one did, which is why
// the races inotify is famous for — a file created in a new directory before
// the watch on it exists — cost nothing here. The directory's own creation
// already raised the flag, and the sync that follows reads the whole tree.

use std::{
    collections::HashMap,
    ffi::{CString, OsStr, OsString},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::engine::log_line;

/// The event the window listens for. Carries the pair's name.
pub const EVENT: &str = "sync-dirty";

/// Sent when the watch list has been rebuilt, so the Sync screen can say
/// what is and is not being watched.
pub const STATUS_EVENT: &str = "watch-status";

/// How long the folder has to be quiet before the sync starts. Long enough
/// that saving a file in an editor, which writes, renames and sets times in
/// quick succession, counts as one change; short enough to still feel like
/// an answer to what you just did.
const QUIET_MS: u64 = 5_000;

/// The longest a change may wait for quiet.
///
/// Without this, a folder that is never quiet is never synced: something
/// writing to a log file inside it every couple of seconds would keep the
/// debounce below from ever expiring, and a pair set to sync on changes
/// would quietly fall back to the 15-minute check. After a minute of
/// constant noise the oldest change has waited long enough.
const MAX_WAIT_MS: u64 = 60_000;

/// The ceiling: one pair is never signalled more often than this.
///
/// It is not the debounce. It is protection against a circle, because a sync
/// writes into the very folder being watched: bisync brings files down, the
/// kernel reports them, and that looks exactly like a person saving work.
/// The circle closes by itself — the extra run transfers nothing, so it
/// writes nothing, so no new events arrive — but a pair that for some reason
/// keeps rewriting the same file on every run would spin without this.
/// At the floor it degrades to twice a minute, which is still better than
/// the once-a-minute polling it replaces.
const MIN_GAP_MS: u64 = 30_000;

/// Watched folders per pair, and across all pairs. A watch costs about a
/// kilobyte of kernel memory and the user-wide budget is shared with every
/// other program, so a folder with more subfolders than this is watched as
/// far as the budget goes and the card says plainly that the regular check
/// is doing the rest. Silently following half a tree is the one outcome
/// worth avoiding.
const MAX_PER_PAIR: usize = 10_000;
const MAX_TOTAL: usize = 20_000;

/// How often the watched folders are checked for still being there.
const SWEEP_MS: u64 = 60_000;

/// A folder to watch, and the subfolders left out of the pair.
#[derive(Clone, PartialEq)]
pub struct WatchPair {
    pub name: String,
    pub local: PathBuf,
    pub excludes: Vec<String>,
}

/// What the window shows about watching. `problem` is a code, not a
/// sentence: the wording belongs to the locale files.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchState {
    pub name: String,
    /// Folders actually being watched.
    pub folders: usize,
    /// None when all is well. "too-many-folders": the tree is larger than
    /// the budget. "missing": the folder is not there. "no-inotify": the
    /// kernel refused to give us a watcher at all.
    pub problem: Option<String>,
}

struct Shared {
    /// Set by `set_pairs`, taken by the thread.
    want: Option<Vec<WatchPair>>,
    status: Vec<WatchState>,
    /// Write end of the pipe that wakes the thread out of poll().
    wake: Option<i32>,
    running: bool,
}

fn shared() -> &'static Mutex<Shared> {
    static SHARED: OnceLock<Mutex<Shared>> = OnceLock::new();
    SHARED.get_or_init(|| {
        Mutex::new(Shared {
            want: None,
            status: Vec::new(),
            wake: None,
            running: false,
        })
    })
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Hand the watcher the list of folders to follow. Called whenever the sync
/// pairs change, and once at startup; the list replaces the old one.
pub fn set_pairs(app: &AppHandle, pairs: Vec<WatchPair>) {
    let start = {
        let mut sh = shared().lock().unwrap();
        sh.want = Some(pairs);
        if let Some(fd) = sh.wake {
            // One byte to break poll(); the thread drains the pipe.
            unsafe { libc::write(fd, b"x".as_ptr().cast(), 1) };
        }
        let first = !sh.running;
        sh.running = true;
        first
    };
    if start {
        let app = app.clone();
        std::thread::Builder::new()
            .name("monti-watch".into())
            .spawn(move || run(app))
            .ok();
    }
}

pub fn status() -> Vec<WatchState> {
    shared().lock().unwrap().status.clone()
}

/// The pairs that asked to be watched: set to "as soon as something changes"
/// and past their first run. A pair that has never synced is left alone —
/// its first run is a question only a person can answer.
pub fn pairs_to_watch(app: &AppHandle) -> Vec<WatchPair> {
    crate::sync::load_pairs(app)
        .into_iter()
        .filter(|p| p.schedule == "watch" && p.initialized)
        .map(|p| WatchPair {
            name: p.name,
            local: PathBuf::from(p.local),
            excludes: p.excludes,
        })
        .collect()
}

/// Follow the pairs that are set to sync on events. Safe to call at any
/// time: it re-reads sync.json and replaces the watch list.
#[tauri::command(async)]
pub fn watch_sync_pairs(app: AppHandle) -> Vec<WatchState> {
    set_pairs(&app, pairs_to_watch(&app));
    status()
}

#[tauri::command(async)]
pub fn watch_status() -> Vec<WatchState> {
    status()
}

// ---------------------------------------------------------------- pure bits

/// Temporary files that mean nothing happened yet.
///
/// Editors do not write a file, they write a new one beside it: vim creates
/// "4913" to test the directory and ".notes.txt.swp" to hold the session,
/// emacs drops ".#notes.txt", GTK writes ".goutputstream-XXXXXX", browsers
/// write ".part" and ".crdownload". Starting a sync for those means syncing
/// before the person has finished typing — the real save arrives a moment
/// later and is what should start the run.
///
/// This filters what *starts* a sync, not what a sync carries: a temporary
/// file that is genuinely sitting in the folder is still rclone's business,
/// exactly as before.
fn is_noise(name: &str) -> bool {
    if name == "4913" || name.ends_with('~') {
        return true;
    }
    if name.starts_with(".#") || name.starts_with(".goutputstream-") || name.starts_with(".~lock.")
    {
        return true;
    }
    for tail in [".tmp", ".part", ".partial", ".crdownload"] {
        if name.ends_with(tail) {
            return true;
        }
    }
    // Vim swap files: ".notes.txt.swp", ".notes.txt.swo", ".notes.txt.swpx".
    // Only for dotfiles, so a real "firmware.swp" of someone's is not hidden
    // from their own sync.
    name.starts_with('.')
        && name
            .rsplit_once(".sw")
            .is_some_and(|(_, tail)| !tail.is_empty() && tail.len() <= 2)
}

/// Is this path left out of the pair?
///
/// `excludes` are anchored at the root of the pair and apply to both sides —
/// the same list `engine::exclude_rules` turns into rclone filters — so the
/// folder the person hid from the cloud must not wake a sync either.
fn excluded(root: &Path, path: &Path, excludes: &[String]) -> bool {
    let Ok(rel) = path.strip_prefix(root) else {
        return false;
    };
    excludes.iter().any(|ex| {
        let ex = ex.trim_matches('/');
        !ex.trim().is_empty() && (rel == Path::new(ex) || rel.starts_with(ex))
    })
}

/// One inotify record, as read from the kernel.
#[derive(Debug, PartialEq)]
struct RawEvent {
    wd: i32,
    mask: u32,
    name: Option<OsString>,
}

/// Split the bytes read from the inotify fd into records.
///
/// The kernel packs `struct inotify_event` back to back: a 16-byte header
/// (wd, mask, cookie, len) and then `len` bytes of name, NUL-padded to an
/// alignment. A short or truncated tail is dropped rather than guessed at.
fn parse_events(buf: &[u8]) -> Vec<RawEvent> {
    let mut out = Vec::new();
    let mut at = 0usize;
    while at + 16 <= buf.len() {
        let num = |from: usize| -> u32 {
            u32::from_ne_bytes(buf[at + from..at + from + 4].try_into().unwrap())
        };
        let wd = i32::from_ne_bytes(buf[at..at + 4].try_into().unwrap());
        let mask = num(4);
        let len = num(12) as usize;
        let Some(end) = at.checked_add(16 + len).filter(|e| *e <= buf.len()) else {
            break; // truncated record: the next read brings it whole
        };
        let raw = &buf[at + 16..end];
        let name = raw.split(|b| *b == 0).next().unwrap_or(&[]);
        out.push(RawEvent {
            wd,
            mask,
            name: (!name.is_empty()).then(|| OsStr::from_bytes(name).to_os_string()),
        });
        at = end;
    }
    out
}

/// May a pair be signalled now?
///
/// Three rules, and they answer different fears: the folder has to have been
/// quiet for a moment (a save is many events), a change may not wait for that
/// quiet for ever (some folders are never quiet), and no pair is signalled
/// more often than the ceiling (a sync writes into the folder it watches).
fn may_signal(now: u64, first_event: u64, last_event: u64, last_signal: Option<u64>) -> bool {
    if now.saturating_sub(last_event) < QUIET_MS && now.saturating_sub(first_event) < MAX_WAIT_MS {
        return false;
    }
    match last_signal {
        Some(then) => now.saturating_sub(then) >= MIN_GAP_MS,
        None => true,
    }
}

// ------------------------------------------------------------- the watcher

struct Watches {
    fd: i32,
    /// Watch descriptor -> which pair it belongs to, and the folder itself.
    by_wd: HashMap<i32, (String, PathBuf)>,
    pairs: Vec<WatchPair>,
}

const MASK: u32 = libc::IN_CLOSE_WRITE
    | libc::IN_CREATE
    | libc::IN_DELETE
    | libc::IN_MOVED_FROM
    | libc::IN_MOVED_TO
    | libc::IN_DELETE_SELF
    | libc::IN_MOVE_SELF
    | libc::IN_DONT_FOLLOW
    | libc::IN_EXCL_UNLINK
    | libc::IN_ONLYDIR;

impl Watches {
    fn add_one(&mut self, pair: &str, dir: &Path) -> bool {
        let Ok(c) = CString::new(dir.as_os_str().as_bytes()) else {
            return false;
        };
        let wd = unsafe { libc::inotify_add_watch(self.fd, c.as_ptr(), MASK) };
        if wd < 0 {
            return false;
        }
        // A folder already watched comes back with the same descriptor, so
        // re-walking a subtree that was moved in is free of duplicates.
        self.by_wd.insert(wd, (pair.to_string(), dir.to_path_buf()));
        true
    }

    /// Watch `dir` and everything under it, within the budget. Returns how
    /// many folders are now watched for this pair and whether the budget
    /// cut the walk short.
    fn add_tree(&mut self, p: &WatchPair, dir: &Path, budget: &mut usize) -> (usize, bool) {
        let mut added = 0usize;
        let mut cut = false;
        let mut stack = vec![dir.to_path_buf()];
        while let Some(path) = stack.pop() {
            if *budget == 0 || added >= MAX_PER_PAIR {
                cut = true;
                break;
            }
            if !self.add_one(&p.name, &path) {
                continue;
            }
            added += 1;
            *budget -= 1;
            let Ok(entries) = std::fs::read_dir(&path) else {
                continue;
            };
            for e in entries.flatten() {
                let child = e.path();
                // symlink_metadata, not metadata: following a link out of
                // the tree would watch someone else's folder, and a link
                // that points at its own parent would walk forever.
                let is_dir = std::fs::symlink_metadata(&child)
                    .map(|m| m.is_dir())
                    .unwrap_or(false);
                if is_dir && !excluded(&p.local, &child, &p.excludes) {
                    stack.push(child);
                }
            }
        }
        (added, cut)
    }

    /// Forget the watches on a folder and everything under it. Needed when a
    /// folder is moved out of the tree: it still exists, so the kernel sends
    /// no IN_IGNORED, and its later events would be credited to a pair that
    /// no longer contains it.
    fn drop_subtree(&mut self, root: &Path) {
        let gone: Vec<i32> = self
            .by_wd
            .iter()
            .filter(|(_, (_, path))| path.starts_with(root))
            .map(|(wd, _)| *wd)
            .collect();
        for wd in gone {
            unsafe { libc::inotify_rm_watch(self.fd, wd) };
            self.by_wd.remove(&wd);
        }
    }

    fn rebuild(&mut self, app: &AppHandle, pairs: Vec<WatchPair>) {
        let before = shared().lock().unwrap().status.clone();
        for wd in self.by_wd.keys() {
            unsafe { libc::inotify_rm_watch(self.fd, *wd) };
        }
        self.by_wd.clear();
        self.pairs = pairs;

        let mut budget = MAX_TOTAL;
        let mut status = Vec::new();
        let mut said = Vec::new();
        let pairs = self.pairs.clone();
        for p in &pairs {
            if !p.local.is_dir() {
                status.push(WatchState {
                    name: p.name.clone(),
                    folders: 0,
                    problem: Some("missing".into()),
                });
                continue;
            }
            let (folders, cut) = self.add_tree(p, &p.local.clone(), &mut budget);
            status.push(WatchState {
                name: p.name.clone(),
                folders,
                problem: cut.then(|| "too-many-folders".to_string()),
            });
            said.push(format!(
                "watching \"{}\" for changes: {folders} folder(s){}",
                p.name,
                if cut { ", the rest is too many" } else { "" }
            ));
        }
        // The sweep below rebuilds a pair whose folder is missing once a
        // minute for as long as it stays missing; saying the same thing to
        // the log and to the window every minute would be noise, so only a
        // real change is reported.
        let same = before.len() == status.len()
            && before
                .iter()
                .zip(&status)
                .all(|(a, b)| a.name == b.name && a.folders == b.folders && a.problem == b.problem);
        shared().lock().unwrap().status = status.clone();
        if !same {
            for line in said {
                log_line(app, &line);
            }
            // The window asked before this walk finished, so it was handed
            // the old answer; a folder too large to watch would otherwise go
            // unsaid until something else made the screen redraw.
            let _ = app.emit(STATUS_EVENT, status);
        }
    }
}

fn run(app: AppHandle) {
    let fd = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
    if fd < 0 {
        log_line(
            &app,
            "the kernel would not give Monti a folder watcher; pairs set to \
             sync on changes fall back to the regular check",
        );
        let mut sh = shared().lock().unwrap();
        sh.status = sh
            .want
            .take()
            .unwrap_or_default()
            .into_iter()
            .map(|p| WatchState {
                name: p.name,
                folders: 0,
                problem: Some("no-inotify".into()),
            })
            .collect();
        sh.running = false;
        return;
    }
    let mut pipe = [0i32; 2];
    if unsafe { libc::pipe2(pipe.as_mut_ptr(), libc::O_CLOEXEC | libc::O_NONBLOCK) } < 0 {
        unsafe { libc::close(fd) };
        shared().lock().unwrap().running = false;
        return;
    }
    shared().lock().unwrap().wake = Some(pipe[1]);

    let mut w = Watches {
        fd,
        by_wd: HashMap::new(),
        pairs: Vec::new(),
    };
    // When this burst of changes began and when it last grew, per pair, and
    // when the pair was last signalled.
    let mut dirty: HashMap<String, (u64, u64)> = HashMap::new();
    let mut signalled: HashMap<String, u64> = HashMap::new();
    let mut last_sweep = now_ms();

    // 32 KiB holds about 500 records; the kernel queues up to 16384 and
    // reports an overflow if it has to drop any, which this handles.
    #[repr(align(8))]
    struct Buf([u8; 32 * 1024]);
    let mut buf = Buf([0u8; 32 * 1024]);

    log_line(&app, "folder watcher ready");

    loop {
        // The lock is taken and let go in one statement on purpose. Written
        // as `if let Some(want) = shared().lock().unwrap().want.take()` the
        // guard would live to the end of the body — that is what the 2021
        // edition does with a temporary in the scrutinee — and the rebuild
        // inside, which locks again, would wait for a lock this very thread
        // is holding. Measured: the watcher stopped before its first walk
        // and nothing was ever watched.
        let want = shared().lock().unwrap().want.take();
        if let Some(want) = want {
            // The window asks on every refresh of the Sync screen, which is
            // often; tearing thousands of watches down and putting them back
            // for an unchanged list would both cost and, in the gap, lose
            // the very events this exists to catch.
            if want != w.pairs {
                let names: Vec<String> = want.iter().map(|p| p.name.clone()).collect();
                dirty.retain(|k, _| names.contains(k));
                signalled.retain(|k, _| names.contains(k));
                w.rebuild(&app, want);
            }
        }

        let mut fds = [
            libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: pipe[0],
                events: libc::POLLIN,
                revents: 0,
            },
        ];
        // Nothing pending means nothing to wake up for except the sweep
        // below; the kernel and the window do the rest of the waking.
        let timeout = if dirty.is_empty() {
            SWEEP_MS as i32
        } else {
            1000
        };
        let n = unsafe { libc::poll(fds.as_mut_ptr(), 2, timeout) };
        if n < 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            log_line(&app, &format!("folder watcher stopped: {err}"));
            break;
        }

        if fds[1].revents & libc::POLLIN != 0 {
            let mut sink = [0u8; 64];
            while unsafe { libc::read(pipe[0], sink.as_mut_ptr().cast(), sink.len()) } > 0 {}
        }

        if fds[0].revents & libc::POLLIN != 0 {
            loop {
                let got =
                    unsafe { libc::read(fd, buf.0.as_mut_ptr().cast(), buf.0.len()) } as isize;
                if got <= 0 {
                    break; // EAGAIN: the queue is drained
                }
                for ev in parse_events(&buf.0[..got as usize]) {
                    handle(&mut w, &ev, &mut dirty);
                }
            }
        }

        let now = now_ms();
        // A folder that was deleted and made again — a restored backup, a
        // disk that came back, a folder someone renamed and renamed back —
        // takes its watches with it when it goes, and the kernel says
        // nothing more about it afterwards. Nothing else would ever put
        // them back, so once a minute the roots are checked and a missing
        // one is walked again.
        if now.saturating_sub(last_sweep) >= SWEEP_MS {
            last_sweep = now;
            let watched: Vec<PathBuf> = w.by_wd.values().map(|(_, p)| p.clone()).collect();
            if w.pairs.iter().any(|p| !watched.contains(&p.local)) {
                let pairs = w.pairs.clone();
                w.rebuild(&app, pairs);
            }
        }

        let ready: Vec<String> = dirty
            .iter()
            .filter(|(name, (first, last))| {
                may_signal(now, *first, *last, signalled.get(*name).copied())
            })
            .map(|(name, _)| name.clone())
            .collect();
        for name in ready {
            dirty.remove(&name);
            signalled.insert(name.clone(), now);
            log_line(&app, &format!("\"{name}\" changed on this computer"));
            let _ = app.emit(EVENT, name);
        }
    }

    unsafe {
        libc::close(pipe[0]);
        libc::close(pipe[1]);
        libc::close(fd);
    }
    let mut sh = shared().lock().unwrap();
    sh.wake = None;
    sh.running = false;
}

/// One event: decide whether it counts, and keep the watch list in step with
/// folders that appeared, moved or went away.
fn handle(w: &mut Watches, ev: &RawEvent, dirty: &mut HashMap<String, (u64, u64)>) {
    // The queue overflowed and the kernel dropped events. Which pair they
    // belonged to is gone with them, so every watched pair is assumed dirty
    // — the point of this module is a yes-or-no answer, and "maybe" has to
    // round up.
    if ev.mask & libc::IN_Q_OVERFLOW != 0 {
        let now = now_ms();
        for p in &w.pairs {
            mark(dirty, &p.name, now);
        }
        return;
    }
    let Some((pair, dir)) = w.by_wd.get(&ev.wd).cloned() else {
        return; // a watch we have already dropped
    };
    if ev.mask & libc::IN_IGNORED != 0 {
        w.by_wd.remove(&ev.wd);
        return;
    }
    let Some(p) = w.pairs.iter().find(|p| p.name == pair).cloned() else {
        return;
    };

    let path = match &ev.name {
        Some(n) => dir.join(n),
        None => dir.clone(), // the watched folder itself
    };
    if excluded(&p.local, &path, &p.excludes) {
        return;
    }
    let is_dir = ev.mask & libc::IN_ISDIR != 0;
    if !is_dir {
        if let Some(name) = ev.name.as_ref().and_then(|n| n.to_str()) {
            if is_noise(name) {
                return;
            }
        }
    }

    // A folder that appeared has to be watched before anything is saved in
    // it; one that was moved away must stop counting for this pair.
    if is_dir && ev.mask & (libc::IN_CREATE | libc::IN_MOVED_TO) != 0 {
        let mut budget = MAX_TOTAL.saturating_sub(w.by_wd.len());
        w.add_tree(&p, &path, &mut budget);
    }
    if is_dir && ev.mask & libc::IN_MOVED_FROM != 0 {
        w.drop_subtree(&path);
    }

    mark(dirty, &pair, now_ms());
}

/// Note that a pair changed: keep when the burst started, move when it last
/// grew. The first of the two is what stops a never-quiet folder from
/// waiting for ever.
fn mark(dirty: &mut HashMap<String, (u64, u64)>, pair: &str, now: u64) {
    dirty
        .entry(pair.to_string())
        .and_modify(|(_, last)| *last = now)
        .or_insert((now, now));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build the bytes the kernel would hand us, so the parser is tested
    /// against the real layout and not against itself.
    fn record(wd: i32, mask: u32, name: &str) -> Vec<u8> {
        let mut name = name.as_bytes().to_vec();
        if !name.is_empty() {
            name.push(0);
            while !name.len().is_multiple_of(8) {
                name.push(0); // the kernel pads the name
            }
        }
        let mut out = Vec::new();
        out.extend_from_slice(&wd.to_ne_bytes());
        out.extend_from_slice(&mask.to_ne_bytes());
        out.extend_from_slice(&0u32.to_ne_bytes()); // cookie
        out.extend_from_slice(&(name.len() as u32).to_ne_bytes());
        out.extend_from_slice(&name);
        out
    }

    #[test]
    fn reads_two_events_in_one_buffer() {
        let mut buf = record(1, libc::IN_CLOSE_WRITE, "notes.txt");
        buf.extend(record(2, libc::IN_CREATE | libc::IN_ISDIR, "Trips"));
        let got = parse_events(&buf);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].wd, 1);
        assert_eq!(got[0].name.as_deref(), Some(OsStr::new("notes.txt")));
        assert_eq!(got[1].mask & libc::IN_ISDIR, libc::IN_ISDIR);
        assert_eq!(got[1].name.as_deref(), Some(OsStr::new("Trips")));
    }

    #[test]
    fn an_event_without_a_name_is_the_folder_itself() {
        let got = parse_events(&record(7, libc::IN_DELETE_SELF, ""));
        assert_eq!(
            got,
            vec![RawEvent {
                wd: 7,
                mask: libc::IN_DELETE_SELF,
                name: None
            }]
        );
    }

    #[test]
    fn a_truncated_record_is_left_for_the_next_read() {
        let whole = record(1, libc::IN_CREATE, "a.txt");
        let cut = &whole[..whole.len() - 3];
        assert!(parse_events(cut).is_empty());
    }

    #[test]
    fn editor_scratch_files_do_not_start_a_sync() {
        for name in [
            "4913",
            "notes.txt~",
            ".notes.txt.swp",
            ".notes.txt.swpx",
            ".#notes.txt",
            ".goutputstream-AB12CD",
            ".~lock.budget.ods#",
            "film.mkv.part",
            "film.mkv.crdownload",
            "half.tmp",
        ] {
            assert!(is_noise(name), "{name} should not start a sync");
        }
    }

    #[test]
    fn real_files_do_start_a_sync() {
        for name in [
            "notes.txt",
            "budget.ods",
            "firmware.swp",
            "report.conflict1",
            ".hidden-but-real",
            "a~b.txt",
        ] {
            assert!(!is_noise(name), "{name} should start a sync");
        }
    }

    #[test]
    fn a_hidden_folder_stays_hidden_from_the_watcher() {
        let root = Path::new("/home/me/Docs");
        let ex = vec!["Photos".to_string(), "Work/Old".to_string()];
        assert!(excluded(root, Path::new("/home/me/Docs/Photos"), &ex));
        assert!(excluded(
            root,
            Path::new("/home/me/Docs/Photos/2024/a.jpg"),
            &ex
        ));
        assert!(excluded(root, Path::new("/home/me/Docs/Work/Old/x"), &ex));
        assert!(!excluded(root, Path::new("/home/me/Docs/Work/New"), &ex));
        // The anchor matters: a folder of the same name deeper in the tree
        // was never excluded, exactly as the rclone filter has it.
        assert!(!excluded(
            root,
            Path::new("/home/me/Docs/Backup/Photos"),
            &ex
        ));
        // Outside the pair entirely.
        assert!(!excluded(root, Path::new("/etc/passwd"), &ex));
    }

    #[test]
    fn one_save_is_one_signal() {
        // A burst from 0 to 1s; nothing is signalled until the folder has
        // been quiet, and then only once.
        assert!(!may_signal(1_000, 0, 1_000, None));
        assert!(!may_signal(5_999, 0, 1_000, None));
        assert!(may_signal(6_000, 0, 1_000, None));
    }

    #[test]
    fn a_folder_that_is_never_quiet_is_still_synced() {
        // Something writes every second and the quiet never comes. Up to a
        // minute that is worth waiting out; past it, the oldest change has
        // waited long enough.
        assert!(!may_signal(30_000, 0, 29_800, None));
        assert!(may_signal(60_000, 0, 59_800, None));
    }

    /// The one test that talks to the kernel instead of to our own idea of
    /// it: a real tree, a real inotify descriptor, real saves.
    #[test]
    fn the_kernel_tells_us_about_a_real_save() {
        let root = std::env::temp_dir().join(format!("monti-watch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("Work")).unwrap();
        std::fs::create_dir_all(root.join("Photos/2024")).unwrap();

        let fd = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
        assert!(fd >= 0, "no inotify descriptor");
        let p = WatchPair {
            name: "Docs".into(),
            local: root.clone(),
            excludes: vec!["Photos".into()],
        };
        let mut w = Watches {
            fd,
            by_wd: HashMap::new(),
            pairs: vec![p.clone()],
        };
        let mut budget = MAX_TOTAL;
        let (folders, cut) = w.add_tree(&p, &root, &mut budget);
        // The root and Work. Photos is left out of the pair, so it is left
        // out of the watching too, and 2024 under it is never reached.
        assert_eq!((folders, cut), (2, false));

        let mut dirty: HashMap<String, (u64, u64)> = HashMap::new();
        let drain = |w: &mut Watches, dirty: &mut HashMap<String, (u64, u64)>| {
            let mut fds = [libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            }];
            unsafe { libc::poll(fds.as_mut_ptr(), 1, 2000) };
            let mut buf = [0u8; 8192];
            loop {
                let got = unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) } as isize;
                if got <= 0 {
                    break;
                }
                for ev in parse_events(&buf[..got as usize]) {
                    handle(w, &ev, dirty);
                }
            }
        };

        std::fs::write(root.join("Work/notes.txt"), "hello").unwrap();
        drain(&mut w, &mut dirty);
        assert!(dirty.contains_key("Docs"), "a saved file went unnoticed");

        // Nothing below counts, so the flag stays down.
        dirty.clear();
        std::fs::write(root.join("Work/.notes.txt.swp"), "vim").unwrap();
        std::fs::write(root.join("Photos/2024/a.jpg"), "jpeg").unwrap();
        drain(&mut w, &mut dirty);
        assert!(
            dirty.is_empty(),
            "scratch files and hidden folders woke a sync"
        );

        // A folder made after the watching started has to be watched too,
        // or everything saved in it from then on is invisible.
        std::fs::create_dir(root.join("Work/Trips")).unwrap();
        drain(&mut w, &mut dirty);
        dirty.clear();
        std::fs::write(root.join("Work/Trips/plan.md"), "Lisbon").unwrap();
        drain(&mut w, &mut dirty);
        assert!(dirty.contains_key("Docs"), "a new folder was not followed");
        assert_eq!(w.by_wd.len(), 3);

        // A folder that arrives already full — moved in from elsewhere,
        // rather than made here — and one that leaves the same way. The
        // kernel says nothing more about a folder moved out, so its watches
        // have to go, or its later events would be credited to this pair.
        let outside = std::env::temp_dir().join(format!("monti-watch-out-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&outside);
        std::fs::create_dir_all(outside.join("Moved")).unwrap();
        std::fs::write(outside.join("Moved/old.txt"), "brought along").unwrap();

        std::fs::rename(outside.join("Moved"), root.join("Work/Moved")).unwrap();
        drain(&mut w, &mut dirty);
        assert!(
            dirty.contains_key("Docs"),
            "a folder moved in went unnoticed"
        );
        dirty.clear();
        std::fs::write(root.join("Work/Moved/new.txt"), "saved here now").unwrap();
        drain(&mut w, &mut dirty);
        assert!(
            dirty.contains_key("Docs"),
            "a folder moved in was not followed"
        );

        std::fs::rename(root.join("Work/Moved"), outside.join("Moved")).unwrap();
        drain(&mut w, &mut dirty);
        dirty.clear();
        std::fs::write(outside.join("Moved/later.txt"), "no longer theirs").unwrap();
        drain(&mut w, &mut dirty);
        assert!(dirty.is_empty(), "a folder moved out still wakes the pair");

        unsafe { libc::close(fd) };
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&outside);
    }

    #[test]
    fn the_ceiling_holds_a_second_signal_back() {
        // Quiet long enough, but the pair was signalled 10s ago: a sync is
        // running or has just finished, and its own writes must not start
        // another one.
        assert!(!may_signal(60_000, 50_000, 50_000, Some(50_000)));
        assert!(may_signal(80_001, 50_000, 50_000, Some(50_000)));
    }
}
