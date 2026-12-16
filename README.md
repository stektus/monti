# ⛰️ Monti

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platform: Linux](https://img.shields.io/badge/platform-Linux-FCC624?logo=linux&logoColor=black)](#)
[![Powered by rclone](https://img.shields.io/badge/powered%20by-rclone-3f79ad)](https://rclone.org)
[![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri-24C8DB?logo=tauri&logoColor=white)](https://tauri.app)

**Mount your clouds.** Google Drive, Dropbox, MEGA, Proton Drive, Backblaze,
your own Nextcloud — fifteen of them, and any one becomes a normal folder on
your Linux desktop: open it in your file manager, edit files, save them. No
terminal, no config files, no sync folder eating your disk.

[![Ninety seconds of Monti](https://i.ytimg.com/vi/YKLINXf5r9Q/maxresdefault.jpg)](https://www.youtube.com/shorts/YKLINXf5r9Q)

<sub>Ninety seconds, start to finish: adding a cloud, choosing which folders
it carries, the folder open in the file manager, a two-way sync, an encrypted
drive whose file names the provider never sees, and the tray it lives in.</sub>

There is a page too, if you would rather read than watch:
**[stektus.github.io/monti](https://stektus.github.io/monti/)** — the same
tour in text, including what a cloud actually says when it refuses and what
Monti says instead.

*Monti* — from **mount**, and Italian for *mountains*: the place where clouds
come down to earth.

> Status: **beta.** I write it for Linux and nothing else. It works, and it is
> honest about what it does — but expect rough edges, and please report them.

## The problem

Google has never shipped a Drive client for Linux, and the alternatives all ask
for something:

| | |
|---|---|
| **Sync clients** (Insync, overGrive) | download a second copy of everything onto your disk, and cost money |
| **The web interface** | no normal "open, edit, save" — you download, edit, re-upload |
| **rclone** | excellent and free, but it lives in the terminal: config wizards, mount flags, systemd units |

[rclone](https://rclone.org) already solves the hard part. What was missing is
a way to use it without becoming an rclone expert. That is Monti.

## What Monti does

- **Your cloud is a folder.** It appears in `~/CloudDrives/`, and every app —
  Dolphin, Nautilus, LibreOffice, KeePassXC — treats it like any other folder.
- **Or a folder that works offline.** A synced folder is a real copy on this
  computer, kept the same as a cloud folder in both directions — the Dropbox
  arrangement, for the times a mounted drive is the wrong tool.
- **A sync that starts when you save, not when a clock says so.** Set a pair
  to sync as soon as something changes and Monti watches the folder: a few
  seconds after you save, the file is on its way. Changes made in the cloud
  are still found by the regular check.
- **Nothing is downloaded until you open it.** No full copy of your cloud on
  disk; files arrive when you actually open them.
- **Only the folders you want.** Tick the folders a drive carries — a 2 TB
  cloud does not have to arrive whole. The rest stays in the cloud, untouched.
- **An encrypted drive if you want one.** Files are encrypted here, names
  included, so the provider stores gibberish; you see your files.
- **Sign in the way the provider does it.** Google, Dropbox and the rest send
  you to the browser and Monti never sees the password. The ones that do not
  use a browser — Backblaze keys, a MEGA or Koofr password, Proton with its
  two-factor code, a Storj grant, a Jottacloud token — are typed into the
  dialog, and the sign-in is tried while it is still open: if the provider
  says no, nothing is added and the dialog says which half was wrong.
- **A config under a password stays under a password.** rclone can encrypt its
  own config file. Monti asks you for that password in a dialog rather than
  asking you to take it off; it is held in memory while the app runs and never
  written to disk, so the file on your computer stays exactly as unreadable as
  you made it. If it has no password yet, Settings can put one on, change it,
  or take it off — rclone does the encrypting, so a file Monti locked opens in
  a terminal like any other, and one locked in a terminal opens here.
- **Your drives survive quitting the app.** Close Monti and your folders keep
  working; it reconnects to its background engine on the next start.
- **You can see how full the cloud is** on every drive, and Monti says
  something before the cache fills your own disk.
- **It looks like the rest of your desktop** — light or dark, following your
  system settings, or whichever you pick.
- **In your language.** English, Ukrainian and Russian; it follows your
  desktop's locale, or you pick one in Settings. Messages coming straight
  from the engine stay in English — they are rclone's own words.
- **It can be used without seeing it.** Every control carries its name and
  its explanation for a screen reader, each drive is a group that says which
  drive it is and whether it is mounted, and what happens — mounting,
  mounted, disconnected, a sync finished — is said out loud. The keyboard
  reaches everything, and you can see where it is.
- **A speed limit** so a big transfer does not take the whole connection, and
  a list of what has been transferred.
- **It notices when a drive goes away** — unmounted from a terminal, or a
  mount that dies — and says so on the desktop, from the tray, without a
  window open.
- **It tells you the truth.** How much disk the cache is using, what a button
  is about to delete, when something is still uploading — and what the
  provider's error actually means, with its own words kept underneath.
- **A drive's folder is not a trap when the drive is away.** Save something
  into it while the drive is unmounted and it would land on your disk instead
  of the cloud — and block the next mount. Monti leaves that folder read-only
  until the drive is back, so the save fails instead of disappearing.
- **A drive your file manager would hide gets a place in its sidebar.** One
  mounted outside your home folder is listed nowhere; Monti puts it in the
  sidebar while it is connected and takes it back out afterwards.
- **The tray does something.** Engine state at a glance, and one click to
  mount or unmount a drive without opening the window — plus *Unmount all*
  before you undock or suspend.
- **Start on login means the drives, not the window.** Monti comes up in the
  background; open it from the tray, or by starting it again.
- **Or a drive that needs no app at all.** *Mount at login, without Monti* in a
  drive's settings writes a systemd user service for that one drive — the same
  folder, cache limit and hidden folders Monti would use. The drive is there
  after a reboot whether or not anything starts it, and systemd puts the mount
  back if it dies. Turning it off stops the service and deletes the file.
- **And the same drive on your server.** *Take this drive to another machine*
  hands you that unit written for somewhere else — `%h` where the home
  directory goes, so nothing needs editing — the same mount as one command for
  a machine without systemd, and how to get the sign-in over there without
  posting a token anywhere. Monti does nothing on that machine; it writes the
  text and you carry it.

## Screenshots

Every picture below is a real run of this version — a WebDAV server and an
SFTP server on the same machine standing in for two clouds, with an encrypted
drive on top of one of them. Light and dark alternate, because both are the
same build: Monti follows the desktop unless you tell it otherwise.

| | |
|---|---|
| ![Your drives](docs/screenshot-main.png) | **Your drives** — every cloud as a card: mounted or not, where it lives on this computer, how full the cloud is. The window is one build in two themes. |
| ![Choosing folders](docs/screenshot-folders.png) | **Only the folders you want** — tick what a drive carries. The rest stays in the cloud and never appears on this computer. |
| ![Synced folders](docs/screenshot-sync.png) | **Synced folders** — a real local copy kept the same in both directions, for the folder you work in rather than the drive you browse. |
| ![The first sync](docs/screenshot-firstsync.png) | **Before the first sync** — how much the cloud side holds and how much room is left here, and which side wins if a file exists on both. The first run is the only one that can overwrite. |
| ![An encrypted drive](docs/screenshot-encrypted.png) | **An encrypted drive** — stored inside a drive you already have. Contents and names are encrypted here, and the warning about the password is not in the small print. |
| ![Add a cloud](docs/screenshot-add-cloud.png) | **Adding a cloud** — pick a provider, give it a name, sign in. The API-key wizard is there when you want it, folded away when you don't. |
| ![Drive settings](docs/screenshot-drive-settings.png) | **Per-drive settings** — where it mounts, whether it mounts on start, read-only mode, cache limit, which folders it carries, how much it has cached right now, and a way to sign in again when a password changes. |
| ![A new synced pair](docs/screenshot-newsync.png) | **Setting up a sync** — a folder here, a folder in the cloud, how often, and what to do when both sides changed. **Browse…** opens your file manager's picker. |
| ![Settings](docs/screenshot-settings.png) | **Settings** — theme, start on login, keep drives mounted after quitting, tray, notifications, a speed limit, and what the engine has moved since it started. |
| ![Setting a password on the rclone config](docs/screenshot-config-password.png) | **A password on the config itself** — rclone can encrypt the file that holds every cloud you have connected. Settings puts one on, changes it, or takes it off; the warning about losing it is not in the small print either. |
| ![Storage](docs/screenshot-storage.png) | **Storage** — what the cache costs you and how much room is left, because a cache that quietly fills the disk is the classic way rclone mounts go wrong. |
| ![Disconnecting a drive](docs/screenshot-disconnect.png) | **Removing a drive** — the dialog lists exactly what happens, including the folder it deletes, and lets you clear the cache in the same click. |

## Mount or sync?

Both are in Monti, and they answer different questions.

| | **Mounted drive** | **Synced folder** |
|---|---|---|
| Disk used | only what you opened | a full copy |
| Works with no network | no | yes, catches up later |
| Opening a file | downloads it first | instant |
| Scope | the whole drive | one folder |
| Can go wrong by | nothing — one copy | the same file changed in two places |

Rule of thumb: mount the drive you browse, sync the folder you work in.

A pair runs on a schedule you pick: only when you press Sync, as soon as
something changes, when Monti starts, or every 15 minutes or hour. **As soon
as something changes** means the folder on this computer is watched by the
kernel, so saving a file starts the sync within seconds instead of waiting
for the next tick. Only this side can be watched — rclone's own change
notifications belong to a mounted drive, not to a folder pair — so what
someone else changes in the cloud is found by a check every 15 minutes, and
the dialog says so plainly.

Syncing runs while Monti is running — Monti is not a background service, and
the Sync screen says so rather than pretending otherwise. The first sync of a
pair asks which side wins if a file exists on both, because it is the only run
that can overwrite anything. After that, a file changed on both sides is never
resolved by deleting: the version that loses is kept beside the winner and
Monti asks what to do with it. A deletion is carried to the other side only
after you confirm it.

## Pain points this closes

I built Monti around the things that actually go wrong with rclone mounts:

- **The cache eating your disk.** Mounts need a full disk cache to let apps save
  files in place. Left unbounded, it grows until the disk is gone — the single
  most common rclone-mount complaint. Monti gives every drive a sane limit by
  default, shows the size on the card, and lets you clear it in one click.
- **Files that save "successfully" but never arrive.** Unmounting while uploads
  are queued is silent data loss. Monti checks before unmounting and before
  quitting, and says so plainly.
- **Drives disappearing when you close the window.** The engine runs
  independently, and Monti re-adopts it — after verifying it really is the
  process it left behind, not something else on the same port.
- **A dead engine looking like a broken cloud.** A health check spots it within
  seconds and restores every mount, with its exact options, on one click.
- **Two mounts of one remote corrupting files.** Monti refuses to double-mount,
  and shows mounts made outside itself instead of ignoring them.
- **Saving into a cloud folder that is not mounted.** The file goes to the
  local disk without a word, and the drive then refuses to mount over the
  folder it is sitting in. Monti keeps that folder read-only while the drive
  is away, so the save fails at the moment you make it.
- **An app that asks you to weaken your setup.** The usual answer to an
  encrypted rclone config is "open a terminal and remove the password", which
  is the wrong way round. Monti asks for it at the moment something actually
  needs the config, and declining is not a wall: the drives page shows a lock,
  and mounting a drive, adding a cloud or starting a sync brings the question
  back. Whatever was waiting — drives from the last run, syncs due to start —
  runs by itself the moment it is unlocked.
- **rclone's shared API key being retired during 2026.** Monti walks you through
  creating your own key, including publishing the app — the step everyone
  misses, and the one that decides whether the drive keeps working after a
  week or drops off every seven days.

## Install

One command, any distro:

```bash
curl -fsSL https://raw.githubusercontent.com/stektus/monti/main/install.sh | bash
```

It checks FUSE (offers to install it), downloads the latest release, verifies it
against the published checksums and adds Monti to your application menu.
Everything lands in your home directory — no root files touched.
Uninstall with `./install.sh --uninstall` (see [Uninstall](#uninstall)).

Prefer packages? Grab them from the
[latest release](https://github.com/stektus/monti/releases/latest):

| Package | For | On disk |
|---|---|---|
| `.AppImage` | any distro — `chmod +x` and run | ~80 MB |
| `.deb` | Debian, Ubuntu, Mint | ~18 MB |
| `.rpm` | Fedora, openSUSE | ~18 MB |

The AppImage carries its own copy of the desktop libraries, which is why it is
larger; the packages use the ones your system already has.

The AppImage also carries update information and is published with a
`.AppImage.zsync` file beside it, so an AppImage manager — AppImageUpdate,
AppImageLauncher, AM/AppMan — recognises which application it is holding,
notices a new release and downloads only the blocks that changed, a few
megabytes instead of eighty. A release marked as a pre-release is skipped,
which is how a version that turned out to be broken is taken out of
everyone's updater. Monti itself never looks for updates: nothing leaves your
machine unless you ask it to.

**On Arch, Manjaro or EndeavourOS** you can have a real pacman package instead:

```bash
git clone https://github.com/stektus/monti && cd monti/packaging/aur
makepkg -si
```

It repackages the release `.deb` and checks it against the checksums in the
`PKGBUILD`. (Not on the AUR: it is not accepting new maintainer accounts.)

### Uninstall

```bash
curl -fsSL https://raw.githubusercontent.com/stektus/monti/main/install.sh | bash -s -- --uninstall
```

It removes the app, its menu entry and the autostart file, then asks about
the two things worth a question:

- **App data** — the engine Monti downloaded, its logs and the list of synced
  folders (`~/.local/share/io.github.stektus.monti`).
- **Cached file copies** — what mounted drives kept on disk from the files you
  opened (`~/.cache/rclone/vfs`). It tells you the size first; these are
  copies, the originals are in your cloud.

It also clears the sync bookkeeping (`~/.cache/rclone/bisync`) and removes
`~/CloudDrives` **only if it is empty** — a mount folder with files in it is
left alone, because that is either not ours or something that never reached
the cloud. Your rclone config (`~/.config/rclone`) and everything in your
clouds are never touched.

Installed a package instead? Remove it the way you installed it, then run the
same script for the user-level leftovers:

```bash
sudo apt remove monti        # Debian, Ubuntu, Mint
sudo dnf remove monti        # Fedora, openSUSE
sudo pacman -R monti-bin     # Arch, from the PKGBUILD above
```

### Rather not pipe a script into bash?

Fair. Here is the same install by hand — the script does nothing else:

```bash
mkdir -p ~/Applications && cd ~/Applications
tag=$(curl -fsSLI -o /dev/null -w '%{url_effective}' \
      https://github.com/stektus/monti/releases/latest | sed 's|.*/||')
base=https://github.com/stektus/monti/releases/download/$tag
arch=$([ "$(uname -m)" = x86_64 ] && echo amd64 || echo aarch64)
curl -fLO "$base/Monti_${tag#v}_${arch}.AppImage"
curl -fLO "$base/SHA256SUMS"
sha256sum --ignore-missing -c SHA256SUMS   # must say "…AppImage: OK"
mv Monti_*.AppImage Monti.AppImage         # so the next version replaces it
chmod +x Monti.AppImage
./Monti.AppImage --version                 # prints the version and exits
```

To get it in the application menu, save this as
`~/.local/share/applications/monti.desktop` (with your own user name in
`Exec`):

```ini
[Desktop Entry]
Type=Application
Name=Monti
Comment=Mount your clouds
Exec=/home/YOU/Applications/Monti.AppImage
Icon=monti
Terminal=false
Categories=Utility;
StartupWMClass=monti
```

To remove it all: delete the AppImage, that `.desktop` file,
`~/.config/autostart/monti.desktop` and `~/.local/share/io.github.stektus.monti/`.

### What it needs

- **A desktop Linux with glibc 2.35 or newer** — Ubuntu 22.04+, Debian 12+,
  Fedora 36+, openSUSE Tumbleweed, Arch and derivatives. The installer checks
  and tells you if your system is older, instead of leaving you with a window
  that never opens.
- **FUSE3**, which rclone uses to mount drives. Preinstalled on most desktops;
  the installer offers to add it if missing.
- **x86_64 or arm64.** Every release carries both; the installer picks the
  right one.

The AppImage carries its own GTK and WebKit, and takes the C library, the
graphics stack and fonts from your system. Every release is launched on
**Debian 12, Ubuntu 24.04, Fedora 42 and Arch** before it is published, and is
rejected if the window does not draw. (The arm64 build sees the first three:
Arch publishes no official arm64 image.)

If rclone is not installed, Monti downloads the official build into its own
folder; no root needed.

## If something goes wrong

**The window is blank / white.** Every release is launched on the
distributions listed above before it is published, and Monti checks whether
the machine can render in hardware before it opens a window — if WebKitGTK
fails anyway, Monti notices, turns acceleration off and restarts itself once.
So this should not happen. If a blank window survives that, turn
**Hardware acceleration** off in Settings → General, or start Monti with the
first of these, and either way please report it:

```bash
WEBKIT_DISABLE_DMABUF_RENDERER=1 ~/Applications/Monti.AppImage   # software
WEBKIT_DISABLE_COMPOSITING_MODE=1 ~/Applications/Monti.AppImage  # last resort
```

**The window's close / minimise / maximise buttons do nothing.** A Wayland
bug in the windowing layer Monti is built on, not in Monti — double-clicking
the title bar usually wakes the buttons up, and starting Monti with
`GDK_BACKEND=x11 monti` avoids it entirely. It is fixed upstream
([tao#1218](https://github.com/tauri-apps/tao/pull/1218)); Monti picks the fix
up as soon as a Tauri release carries it.

**The file manager freezes for several seconds in a cloud folder.** It is
asking how much space is free, and that question goes to the provider. On
Google Drive through rclone's shared API key the answer can take fifteen
seconds or more, because that key is rate-limited for everyone using it —
measured on the same machine, the same provider: 0.3 s with an own key,
17 s with the shared one. Give the drive its own key (drive settings →
*Use my own API key*), which it needs before 2026 is out anyway. Turning off
*Show space information* in Dolphin's status bar settings stops the question
being asked at all.

**No tray icon.** Monti needs a StatusNotifier host and the appindicator
library. On Arch/Manjaro: `sudo pacman -S libayatana-appindicator`. Without it
the app still works — closing the window simply quits instead of hiding.

**A drive shows "mounted · system".** Something outside Monti mounted it — a
systemd unit or a manual `rclone mount`. Monti will not mount it a second time,
because two caches over one remote can corrupt files. Use that folder as it is,
or unmount it from the card and let Monti take over. A drive Monti set up to
mount at login says "mounted · at login" instead, and its switch is in the
drive's settings.

**A drive shows "not mounted · service".** Its *mount at login* service is on
but nothing is mounted — usually the provider refused the sign-in or the folder
was not empty. The reason is in the journal:
`journalctl --user -u monti-<drive>.service`.

**"is mounted at … — unmount it first".** Removing a drive or clearing its cache
needs the mount gone first, so rclone is not reading files while they disappear.

**"Your rclone config is locked".** The config file on this computer is
encrypted, and rclone will not list your drives without the password it is
protected with — the one rclone asks for in a terminal, not a password
belonging to a drive inside. Press *Enter the password*, and everything that
was waiting mounts and syncs on its own. Monti keeps it in memory only, so the
question comes back after a restart, and taking the encryption off outside
Monti is noticed without a word.

**Logs** live in `~/.local/share/io.github.stektus.monti/`: `monti.log` for what
Monti did, `engine.log` for what rclone said. Neither contains passwords or
tokens.

## Something else is broken? Tell me

Monti is in beta, and a bug report is the fastest way it gets better: most of
what I have fixed so far, I fixed because somebody opened an issue.
**[Report a problem](https://github.com/stektus/monti/issues/new/choose)**, and
tell me what you did, what you expected, and what happened instead.

For the rest of it, **Settings → About → Collect a problem report** gathers the
versions, the desktop underneath, your drives and the end of both logs into one
block, shows it to you, and copies it when you press Copy. Nothing leaves your
computer until you paste it. Tokens and passwords are stripped out of it and
your home folder is written as `~`, but your drive names and the folders they
are mounted at are in there — read it before you send it, and trim anything you
would rather not publish.

If the window never draws at all, the button is out of reach; in that case send
the output of running the AppImage from a terminal, or
`journalctl --user -b | grep -i monti`, and the end of `monti.log` and
`engine.log` from the folder above.

## How it works

```
┌────────────────────┐   JSON-RPC (localhost)   ┌──────────────┐
│   Monti (Tauri)    │ ───────────────────────▶ │  rclone rcd  │──▶ FUSE mounts
│  GUI + supervisor  │ ◀─────────────────────── │   (engine)   │──▶ cloud APIs
└────────────────────┘    status / progress     └──────────────┘
```

- Monti spawns `rclone rcd` (rclone's daemon mode) on a random port with random
  credentials and drives it over its JSON API. The credentials never reach the
  browser side of the app, and never appear in the process list.
- Mounts always run with `--vfs-cache-mode full`, because apps that save files
  in place (KeePassXC, office suites) corrupt them otherwise.
- The engine is a separate background process. With *Keep drives mounted after
  quitting* on (the default), closing Monti leaves your folders working; on the
  next start Monti verifies the daemon's identity — pid, start time and actual
  ownership of the port — before reconnecting or sending anything to it.
- OAuth happens in your browser through rclone's own flow, driven over the API
  so no engine restart is needed and no drive gets dropped mid-setup.
- A config password never touches a command line, in either direction. The
  engine receives it in its environment; when Monti sets or changes one,
  rclone asks by running a command — and that command is Monti itself, which
  prints what it was handed and exits.

## Supported clouds

Google Drive, Dropbox, Box, pCloud, Yandex Disk, MEGA, Proton Drive, Koofr
(and Digi Storage), Storj, Jottacloud, OneDrive, Backblaze B2,
and self-hosted storage: WebDAV / Nextcloud, S3-compatible, SFTP.

Six sign in through the browser — Google Drive, Dropbox, Box, pCloud, Yandex
Disk and OneDrive. The rest are signed in from the dialog itself, each in the
form it actually uses: an application key for Backblaze, an account password
for MEGA, an app password for Koofr, a two-factor code for Proton, an access
grant for Storj, a one-time login token for Jottacloud. Whichever it is, the
details are checked before the drive is added — a drive that cannot sign in is
never left in the list to fail later.

On top of any of them you can add an **encrypted drive**: file contents and
file names are encrypted on this computer, so the provider stores gibberish
and only you can read it. Two things are worth knowing before you make one —
both are in the dialog as well:

- **A lost password cannot be recovered.** Not by Monti, not by the provider.
  The files stay encrypted forever.
- **The password is stored on this computer** in rclone's config, scrambled
  but reversible. What encryption protects is the copy in the cloud, not the
  config file on your disk — unless you put a password on that file as well,
  which Settings can do for you.

## Roadmap

Everything this list used to hold is in the app: two-way sync with conflicts
you can settle, selective folders, encrypted drives, per-drive cache limits,
cloud quotas, a speed limit, transfer history, notifications, arm64 builds,
three languages, and every provider named above. The
[changelog](CHANGELOG.md) has what landed when.

What is still open:

- **AUR package** — the PKGBUILD works today (see [Install](#install)); the
  AUR itself is not accepting new maintainer accounts, so it cannot be
  published there yet.
- **Flatpak** — answered, and the answer is no. A mount can be made to work
  from inside the sandbox, but only one way: `fusermount` cannot run in there,
  so the package has to hand that call out to the host through
  `--talk-name=org.freedesktop.Flatpak` — a permission that lets the app run
  anything at all outside the sandbox. An install that looks contained and
  isn't is worse than an AppImage that never claimed to be, so the AppImage
  and the packages stay the answer. The portal that would fix this properly,
  [xdg-desktop-portal#695](https://github.com/flatpak/xdg-desktop-portal/issues/695),
  has been open since 2022.
- **More languages** — the dictionary is one file per language and needs no
  build step, so a translation is a pull request away.

## Building from source

Prerequisites: [Rust](https://rustup.rs), Node.js ≥ 20, and Tauri's Linux system
dependencies:

- Arch/Manjaro: `sudo pacman -S --needed base-devel webkit2gtk-4.1 libayatana-appindicator`
- Debian/Ubuntu: `sudo apt install build-essential libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev patchelf`

```bash
git clone https://github.com/stektus/monti.git
cd monti
npm install
npm run tauri dev      # run in development
npm run tauri build    # .AppImage / .deb / .rpm in src-tauri/target/release/bundle/
```

## Contributing

The most useful thing you can send me is a bug report — Monti is in beta, and
most of what works today works because somebody said it did not. "This screen
confused me" is a report as well; so is trying a provider on hardware or a
desktop I do not have.

Want to touch the code? [CONTRIBUTING.md](CONTRIBUTING.md) has the layout, the
checks to run before a pull request, and the handful of rules that are not up
for debate — no secrets on a command line being the first of them.

## License

[MIT](LICENSE). Monti is an independent project, not affiliated with rclone or
any cloud provider.
