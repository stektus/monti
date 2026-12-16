# Changelog

Notable changes per release. Dates are the release date.

## v0.9.22 — 2026-12-16

- **A synced folder can keep up with you instead of with a clock.** A sync
  pair can now be set to run "as soon as something changes": the folder on
  this computer is watched, and saving a file starts the sync a few seconds
  later instead of at the next scheduled run. This is rclone's oldest open
  wish — asked for since 2015, still the most requested — and the official
  rclone GUI answers it by looking at the folder once a minute. Only the
  side on this computer can be watched: rclone's change notifications
  belong to a mounted drive's VFS and a sync pair has no mount, so the
  dialog says plainly that what changes in the cloud is found by the check
  every 15 minutes, which a watched pair keeps running.
- **Watching costs nothing while nothing happens.** A pair is never started
  more than twice a minute, a change arriving mid-run is acted on after it,
  and the scratch files editors leave behind (`4913`, `.swp`,
  `.goutputstream-*`) are not a reason to sync. A sync writes into the very
  folder it watches, so its own downloads come back as changes — the run
  they provoke transfers nothing and ends quietly, which is what the
  measurement shows: changing both sides at once costs exactly one extra
  run and then silence. A pair whose folder is not on this computer right
  now says so on its card instead of failing over and over.
- **The AppImage can be updated by an AppImage manager.** It now carries
  update information and is published with a `.AppImage.zsync` file beside
  it, so AppImageUpdate, AppImageLauncher or AM/AppMan recognise which
  application and which version they are holding, notice a new release and
  download only the blocks that changed — a few megabytes instead of
  eighty. A release marked as a pre-release, which is how a version that
  turned out to be broken is flagged here, is skipped. Monti itself still
  never looks for updates: nothing leaves your machine unless you ask.
  Asked for in [#5](https://github.com/stektus/monti/issues/5).
- **A sync failing for the same reason twice stops repeating itself.** A
  watched pair can try again twice a minute, so an outage used to arrive as
  a hundred identical desktop notifications.
- **A synced pair is no longer mistaken for a drive.** The ten-minute
  reachability check looked for drive cards across the whole window, and a
  sync pair's card is built from the same parts — so Monti asked the engine
  to look up a drive named after the pair, and then wrote "mounted" over
  that pair's "ready".

## v0.9.21 — 2026-12-15

- **A drive can mount itself at login, without Monti.** Monti's own
  auto-mount only runs while Monti runs, which is no help for the thing
  people keep asking for: a drive that is simply there after a reboot,
  whether or not anybody starts a GUI. A switch in the drive's settings
  writes one systemd user service for that drive — the same rclone, the
  same folder, cache limit and hidden folders Monti would have used
  itself — and starts it. systemd puts the mount back if it dies, even
  with the app closed. Turning the switch off stops the service and
  deletes the file; Monti writes only the file it owns and never touches
  a unit somebody else wrote, and it takes its own away when the drive is
  removed.
- **And the same drive can go to your server.** "Take this drive to
  another machine" hands you that unit written for somewhere else — `%h`
  where the home directory goes, so nothing needs editing on arrival —
  the same mount as one command for a machine without systemd, and the
  steps around it: how to get the sign-in there without posting a token
  anywhere, that `/usr/bin/rclone` is a guess worth checking, and that a
  user service dies with its last session unless the account lingers.
  Nothing is sent anywhere. It is text, and you carry it.
- **The cards tell the two kinds of mount apart.** A drive mounted by the
  service Monti set up says "mounted · at login" rather than
  "mounted · system", and a service that is on while nothing is mounted
  gets a chip of its own, with the `journalctl` line that says why.

## v0.9.20 — 2026-12-13

- **A drive that drops off comes back by itself.** The laptop sleeps, Wi-Fi
  goes away, rclone is killed: the mount dies while the engine stays
  healthy. Monti used to notice and then say "press Mount on the drive",
  which is a note, not a watchdog. A drive set to mount by itself is now
  mounted again, with the same retry ladder that already handles the
  network coming up at login — 10s, 30s, a minute, two, five, ten, then
  every fifteen, for as long as the drive is still there. The dead mount
  left behind in `/proc/mounts` is cleared first, or nothing could mount
  over it. A drive unmounted by hand is left alone: that was a decision.
- **The outbox.** A file saved into a mounted drive reaches the disk cache
  at once and the cloud afterwards — and with no network, "afterwards" can
  be hours, with nothing on screen to say so. The card now carries a line
  while anything is waiting, and it opens the list: which files, how many
  attempts each has survived, which one is moving. "Send now" on a file, or
  on all of them, tells rclone to stop waiting. A file already uploading is
  left to finish.
- **A failed mount is written down.** It used to be said on screen and
  nowhere else, so after an auto-mount at startup the log showed the engine
  coming up and then silence. Now the reason is in `monti.log`, once per
  error rather than once per retry.
- **The walkthrough for your own Google key says what Branding needs.**
  Google keeps an OAuth app in Testing — and a sign-in made with a Testing
  key dies seven days later — until the Branding page is complete: a home
  page, a privacy policy, terms, and the domain registered under Authorized
  domains. The step now says so, and points at
  [monti's own pages](https://stektus.github.io/monti/privacy.html), which
  describe this very app and may be used. It also says to leave the logo
  empty: uploading one sends the app to Google's verification.
- **And it warns before that sign-in runs out.** Monti cannot read an app's
  publishing status, but it knows when the sign-in happened and it can see
  Google trimming the last access token to end with the seven-day window.
  So it says so at the sign-in, where publishing the app is one click, and
  again as the week runs out — and then never again for a drive whose
  sign-in outlived seven days, which is proof the app is published.

## v0.9.19 — 2026-12-11

- **A word before the Google key runs out, not after.** An OAuth app left
  in **Testing** hands out sign-ins that Google kills seven days later to
  the second: the drive works all week and then stops dead with
  `invalid_grant`. Monti cannot read an app's publishing status, but it
  knows when the sign-in happened, and it can see Google trimming the last
  access token to end with the window. So it now says so while there is
  still something to do about it — at the sign-in, where publishing the app
  is one click, and again as the week runs out — and says what to do. A
  sign-in that outlives the seven days proves the app is published, and
  that drive is left alone from then on.
- **A failed mount is written down.** It used to be said on screen and
  nowhere else: after an auto-mount at startup `monti.log` showed the
  engine coming up and then silence, with the reason only in rclone's own
  log, and only until that rotated. Now the log carries it, once per error
  rather than once per retry.
- **Three advisories in `serde_json`.** RUSTSEC-2026-0649, -0650 and -0659,
  all fixed in 1.0.157 inside the same semver range.

## v0.9.18 — 2026-12-06

- **Hungarian.** Monti speaks Hungarian, contributed by
  [@sebi972](https://github.com/sebi972) — the first translation to arrive
  from outside. All 490 phrases, the interface, the settings and the
  Google-key walkthrough included.
- **A chip that tore in half.** "Recommended for Google Drive" sits beside
  "Use my own API key" in the Add-a-cloud dialog, and in any language whose
  words run longer than English's it broke mid-phrase: the rounded
  background split in two and the halves hung outside the box. Reported
  from the Russian interface, and Hungarian did the same. A chip is one
  label, so it now moves to the next line whole rather than breaking inside.
- **Two advisories under the hood.** `cookie` and `url` arrive underneath
  Tauri, and both had fixes inside the same semver range: RUSTSEC-2026-0594
  (private cookie nonces repeating after a fork) and RUSTSEC-2026-0592
  (stack overflow in `Url::origin()` on nested `blob:` URLs). Neither is
  reachable from anything Monti does — it opens no blob URLs and serves no
  cookies — but the audit had been red since 23 November, and an audit
  everyone learns to ignore is worse than no audit.

## v0.9.17 — 2026-11-26

- **OneDrive accounts that could not be connected at all.** Reported from a
  fresh Manjaro install: signing in to OneDrive succeeded, and then the
  setup died on `Failed to query root for drive "b!7ck1…": HTTP error 400 …
  ObjectHandle is Invalid`. Microsoft answers `/me/drives` with everything
  the account has ever touched — that account returned six drives, and five
  of them were plumbing: a metadata archive, a bundle container, three
  named after a bare GUID. The real OneDrive came last, and the drive that
  came first refuses to open its own root. rclone defaults a choice to the
  first item on the list and Monti answered with that default, so the
  sign-in failed every time, on an error the person could do nothing about.
  rclone was not even reporting a dead end: a refused step comes back with
  the error *and* the state to go back to, which means "try another one" —
  and that was being treated as fatal. Now an error that carries a state is
  a reason to go round again with the next drive; drives whose names are
  plainly Microsoft's own plumbing are tried last; and the same id listed
  twice keeps the name a person would recognize, because that account's
  real drive appeared both as `Bundles_b896…` and as `OneDrive`. Where what
  is left is a genuine choice — a work account with several document
  libraries — Monti asks instead of guessing.
- **OneDrive is no longer marked experimental.** The label went up when it
  could fail for reasons Monti could not explain, let alone fix. That
  reason is now known and handled.
- **A Google key that stopped working every seventh day.** An OAuth client
  whose consent screen is still in "Testing" hands out sign-ins that Google
  cancels exactly seven days later — their own words: "Authorizations by a
  test user will expire seven days from the time of consent." The drive
  then stops mounting with `invalid_grant`, and signing in again buys
  another week and no more. Monti's own instructions walked straight into
  it: step four said to add yourself as a test user, which is what
  "Testing" needs, and said nothing about the seventh day. That step is now
  "Publish the app", which settles both problems at once — no test-user
  list to be on, and sign-ins that last. When it has already happened, the
  error now carries the reason and a link to the page that fixes it, shown
  only for drives using their own Google key: on rclone's shared key the
  same refusal means something else.

## v0.9.16 — 2026-11-19

- **Links that open behind the window.** Reported from the Google key
  instructions: the links in "Use my own API key" load the page, but the
  browser stays behind Monti. The GitHub button had the same complaint in
  0.9.14, and the answer then — handing links to the desktop portal, which
  is allowed to raise a window — was only half of it. Raising needs an
  activation token, and the token was read out of Monti's own environment,
  where there is none: measured on COSMIC, a Monti started from a menu, an
  autostart or its tray has no `XDG_ACTIVATION_TOKEN` at all, so the portal
  was called with nothing to raise with, every time. Whether the browser
  came forward was luck — one starting up takes the focus by itself, one
  already running, which is the case right after signing in to Google, does
  not. The token is now asked for at the moment of the press, through GTK,
  which speaks xdg-activation on Wayland and startup notification on X11:
  the same call on whichever desktop is running. Where no portal answers,
  the fallback hands the token to the browser in its environment instead.
  Measured on a stand that records what the portal is given, with the link
  pressed through the accessibility bus because a Wayland client cannot be
  clicked from outside: before, on both Wayland and X11, the options were
  empty; after, the same link in the same dialog carries the token.
- **Folders too.** A file manager that is already open had exactly the same
  trouble, so "Open folder" now carries the token as well.

## v0.9.15 — 2026-11-18

- **An alarm nobody could hear.** A drive that falls away — someone runs
  `fusermount -u`, a mount dies — and an engine that stops are both
  announced on the desktop, and both announcements were unreachable from
  the place Monti spends most of its life. The health check that raises
  them began with "do nothing while the window is hidden", a line copied
  from the polling that paints the transfer pill, which nobody reads from
  the tray. Measured here: with the window hidden, unmounting a drive
  behind Monti's back produced nothing for a minute — the engine was not
  even asked — and starting with `--hidden`, the way autostart starts it,
  killing the engine stayed silent for as long as it was watched. Both now
  arrive in four to five seconds with no window on screen, and the tray
  menu stops claiming a lost drive is still mounted.
- **Monti can be used without seeing it.** Read through the desktop's
  accessibility bus — what a screen reader is handed — most of the app was
  not there. Every switch and drop-down in Settings came through as "check
  box, not checked" with no name at all, because the name, the hint and
  the control are three separate elements and nothing tied them together.
  Each drive card read as a name, a path, a size and then two buttons
  called "Mount" and "⚙" — the same two on every card, never saying which
  drive — and the chip that says whether a drive is mounted was missing
  entirely. Now every setting carries its name and its explanation, every
  dialog is named by the heading it opens with, a card is a group called
  "<drive> — <state>" whose buttons carry the drive's name, the tabs say
  which one is current and move under the arrow keys, and what has no
  place on screen is said out loud instead: mounting, mounted,
  disconnected, sync started, sync finished. The keyboard is visible
  again, too — a focus ring on everything, including the switches, whose
  own checkbox is invisible by design.
- **Folders in the cloud are picked, not spelled.** Setting up a sync used
  to mean typing the path on the cloud side from memory, where a typo is
  an empty sync rather than an error. Monti now asks the drive what is in
  it and shows the folders to choose from, the same way it already chose
  what to leave out.
- **A name that is taken says so while it is being typed**, with a free
  one offered next to it, instead of failing after the whole form is
  filled in.
- **Passwords can be invented here.** Every password field — the encrypted
  folder, the config password — has a button that makes a good one, and an
  eye to read back what was typed before it is saved.
- **Listings from a cloud that reports its own changes are kept for an
  hour.** rclone trusts a directory listing for five minutes by default,
  so a file manager walking a mounted drive stops to ask the provider
  again and again; that is the "Dolphin freezes on an rclone mount"
  complaint. Where the provider can report changes as they happen — Google
  Drive, Dropbox, OneDrive — the listing is kept for an hour and the
  provider's own notifications keep it honest. Where it cannot (S3,
  WebDAV), nothing changes. The log says which of the two a drive got.
- **The SSH key is chosen from a dialog**, which opens in `~/.ssh` and
  offers the private keys already there by name. And the S3 endpoint field
  disappears for Amazon, which does not use one — it was not only
  pointless there, it was being sent to rclone anyway.
- **A drive mounted outside the home folder gets a place in the file
  manager's sidebar.** File managers list a mount inside the home
  directory by themselves; one at `/mnt/work` or `/srv/backup` they do not
  list at all, which is the other half of "my rclone mount is nowhere in
  Files". That one gets a line in the GTK bookmarks while it is mounted,
  and loses it when it is unmounted. Monti only ever adds lines it wrote,
  and keeps a record of them, so a start after a crash clears exactly the
  stale ones. There is a switch for it in Settings → General.
- **Links open in front of you.** Pressing GitHub or rclone.org did
  nothing visible on Wayland: the browser was told to open the page, and
  its window stayed behind Monti's. Links now go through the desktop
  portal with an activation token, which is what brings that window
  forward, and fall back to the old way where there is no portal.

## v0.9.14 — 2026-11-17

v0.9.13 was tagged with everything below except the two fixes at the
top, and never published: its own release build caught the AppImage
failure, which is what that check is for.

- **The AppImage no longer dies where the graphics stack is half there.**
  Turning the accelerated renderer back on (below) puts WebKit on libepoxy,
  which opens `libGLESv2` by name while it runs — so nothing links
  against it, nothing bundles it, and on a machine that has EGL but not that
  library epoxy prints one line and kills the process before a window
  exists. Too early for the fallback to catch. Monti now asks for the
  library as well as for a display before choosing acceleration, and says
  which of the two was missing in the log and the problem report.
- **A fallback can restart the AppImage without FUSE.** Starting the
  `.AppImage` again means mounting it again; where there is no FUSE the
  runtime refuses and the restart lost the application instead of saving
  it. It now asks the runtime to unpack itself instead.
- **The empty screens draw their own icons.** The three "nothing here yet"
  screens showed an emoji — a cloud, a padlock, a pair of arrows. An emoji is
  not a picture, it is a character, and a machine with no emoji font draws it
  as an empty box; the cloud needed a colour font even where the plain glyph
  existed. They are line drawings now, in the same ink as the text beside
  them, and they follow the dark theme.
- **Hardware acceleration is back on, where it works.** Monti used to turn
  WebKitGTK's accelerated renderer off on every machine, because on some it
  cannot create an EGL display and the window comes up blank (v0.4.4). That
  cost everybody else smooth scrolling: with software compositing a list of
  drives scrolls in visible steps. Monti now asks EGL for a display before
  the window is built — surfaceless, on a render node, or the display
  server's own — and only falls back to software when none of them answers.
  If WebKitGTK still gives up, Monti recognises its complaint, writes down
  that acceleration does not work here, and restarts itself in software
  once; the log and the problem report say which path a run used.
  There is also a switch for it in Settings → General, for anyone who wants
  the choice made by hand.

## v0.9.12 — 2026-11-15

- **A problem report you can collect from inside the app.** Settings → About
  gathers the versions, the distro and kernel, the desktop and session, how
  Monti was packaged, the drives it has mounted and the end of both logs into
  one block, shows it to you, and copies it on a press. Nothing is uploaded.
  Asking somebody to find a file under a reversed domain name in a hidden
  folder is where most bug reports stopped.
  The report is scrubbed on the way out: a line naming a token, a password, a
  secret, an authorization header or a cookie keeps the field name and loses
  the value, and the home directory is written as `~` — a report goes to
  strangers, and a home directory names its owner.
- **The drive list stops throwing itself away.** It was rebuilt whole after
  every action and on every switch back to the Drives view, so whatever the
  pointer was over stopped existing mid-gesture and a button being tabbed to
  lost the focus with it. Each card now carries a signature of everything it
  shows, and a card whose signature has not moved is left where it is.

## v0.9.11 — 2026-11-14

**Removing a drive has moved off its card.** The buttons on a card change
with the mount state: mounted, the row ended with the settings gear;
unmounted, the same place held *Remove*. The card redraws itself on a timer,
so a drive that unmounted between deciding to open its settings and
clicking could put deletion under the pointer through nobody's mistake.
Removing now lives at the foot of the drive's own settings dialog, apart
from Save and Cancel, and the gear is last on every card in every state.

**The window moves when something changes.** Four transitions covered the
whole interface, so every change was a substitution: tabs swapped with no
hint that the screen had changed, dialogs simply existed where the list had
been, and a drive that takes ten seconds to mount showed nothing but a
greyed-out button. Tabs and dialogs now ease in, a drive being mounted says
*mounting…* while the provider thinks, and drives arriving on screen come in
one after another — only the ones that were not there a moment ago, because
the list is rebuilt on timers too. A desktop asking for reduced motion gets
none of it.

## v0.9.10 — 2026-10-27

**Google is retiring the key rclone signs in with, and Monti now says so.**
rclone has been repeating that warning into its own log for months — "the
shared client_id is being retired and will stop working during 2026" — where
nobody reads it. A Google Drive still on that key now carries a *shared key*
tag, and the drives page names the drives it is true for and points at the
settings section that already walks through making your own. On the page and
nowhere else: those drives work today, and a desktop notification about a
deadline months out is nagging rather than helping.

Only Google drives are named, because Google is the only one of the six
providers here with an API key that is retiring anything. The settings
dialog used to tell a Dropbox or pCloud drive that its key would stop
working during 2026, which was not true of either; it now says what is —
that the key is shared with every other rclone user, and the provider's
rate limits are shared with them too.

**One more way Google says "slow down" is explained.** It has two phrasings
and Monti knew one. The other — "Quota exceeded for quota metric 'Queries'
and limit 'Requests per minute'" — matched neither the rate-limit wording
nor the out-of-space wording, because Google writes "Quota exceeded" with a
space here and "quotaExceeded" without one when an account is full. So it
reached people as raw googleapi text. It now says the provider is asking
Monti to slow down, and the two 403s are pinned apart by a test built from
the real message out of a real log.

## v0.9.9 — 2026-10-27

**Security fixes in dependencies.** rustls had three advisories published
on 14 October — a `Debug` implementation that could print TLS secrets, a
certificate decompression that could allocate a gigabyte before authenticating
anything, and buffered data sent to the wrong server after an ECH rejection —
and its certificate verifier accepted intermediates that had been distrusted.
The bundled root certificates trusted a distrusted emSign intermediate.
`zip`, which unpacks the downloaded rclone, carried three more, one of them
rated critical. All are gone: rustls 0.23.46, rustls-webpki 0.103.16,
webpki-roots 1.0.11, zip 9.

The zip advisories were all about `ZipArchive::extract`, which Monti does not
call — it verifies the download's checksum first, then copies one entry out
by hand and sets the permissions itself. The upgrade happened anyway, because
an audit that is red for a reason nobody reads stops being read.

**A mount folder typed as a plain name now works.** The box is labelled
"Mount folder" and took anything, so "GoogleDrive" went in and was saved —
and then the drive refused to mount, days later, at an auto-mount, with a
complaint about absolute paths nowhere near the box it came from. A plain
name is now read the only way it can sensibly be read: a folder beside the
other drives, `~/CloudDrives/GoogleDrive`. Anything else that is not a path
is refused in the dialog, while the field is still on screen.

## v0.9.8 — 2026-09-20

**A mounted drive that has stopped answering now says so.** Mounting proves
less than it looks: a WebDAV drive mounts without the password ever being
sent, and a drive whose keys the provider withdrew stays mounted and green
while every read inside it fails. One machine logged six hundred refusals in
an afternoon behind a card that said "mounted". Each mounted drive is now
asked, every ten minutes, whether it can still see its own root; one that
cannot is marked *not answering*, with the provider's own words in the
tooltip. Only a refused sign-in is marked — a slow provider or a network
blip is not something to paint on a card.

**Monti's log and rclone's now share a clock.** `monti.log` was written in
UTC and `engine.log` in local time, so one event appeared in the two files
hours apart and every comparison between them was a subtraction done in
somebody's head. Both are local now. The sync history stays in UTC, where a
stored moment has to keep its meaning.

## v0.9.6 — 2026-09-20

**A security fix in a dependency.** rustls, the TLS library underneath the
engine downloader, accepted TLS 1.3 handshake messages that arrived at the
wrong encryption level — RFC 8446 requires ending the connection instead
([RUSTSEC-2026-0285](https://rustsec.org/advisories/RUSTSEC-2026-0285), 5.3
medium, published six days before this release). Monti reaches it through
`ureq`, which fetches the rclone engine and the checksums it is verified
against. Every release up to and including 0.9.5 carries the affected
version; this one carries 0.23.45. Nothing else changed.

## v0.9.5 — 2026-09-20

**A synced folder now says when it last ran, in your own time.** A failure
said only "last sync failed" — whether that was an hour ago or last month was
not written down anywhere you could see. And a successful run was stamped in
UTC, so on a machine three hours off that, the time on the card disagreed
with the clock on the wall. Both lines now carry the local date and time, and
the exact original, to the second and in UTC, is in the tooltip.

The fixes below came out of reading a real engine log rather than looking for
them.

**An expired sign-in is no longer answered with "the network is still
coming up".** The two look alike from inside the window and heal in opposite
ways, and telling them apart was left to nobody: a drive whose token the
provider had refused was retried every ten seconds for four minutes under a
banner blaming a network that was working. Monti now says what actually
happened, straight away, and asks the provider again once an hour instead —
often enough to notice a token renewed in a web interface, rarely enough to
stay out of the way.

**A drive that failed to mount at login is no longer given up on.** Four
attempts inside four minutes were the whole of it, and after that the drive
stayed unmounted until somebody noticed — on a laptop that boots before its
Wi-Fi is up, that meant hours of a folder that was not there. Monti now keeps
trying: ten seconds, then out to ten minutes, then every quarter of an hour
for as long as it runs, quietly after the first few. The reason is said once.
A sign-in mended in the provider's web interface is also picked up on its own
now, without touching Monti.

A drive whose sign-in MEGA no longer accepts said "login with previous auth
keys failed: unexpected end of JSON input" — rclone's words, carrying neither
a 401 nor the word "token", so nothing recognised them and nothing explained
them. Monti now says that the saved sign-in is no longer accepted and where
to renew it.

The engine log filled with errors that were never anybody's problem, and real
ones had to be found among them. Every redraw of the drive list asked each
unmounted drive for cache statistics it cannot have, and rclone logged an
ERROR for every one; the quota of a backend that has no quota — B2 at its
root, Storj, S3 at a bucket — was asked again every few minutes, with the
same result and another ERROR each time. Cache statistics are now asked only
of drives that are mounted, and a backend that says it cannot report a quota
is not asked twice.

## v0.9.4 — 2026-09-06

A mounted drive showed the whole path to its folder while an unmounted one
showed `~/CloudDrives/name`, so the same folder looked like two different
places depending on whether it was mounted. Paths inside your home are now
written the way you write them — the full path is still there, one hover
away. The same applies to a synced pair and to the config file in About.

The sync dialogs wrote that path out in full where the rest of the app had
learned not to: the first-sync question, the delete confirmation, the one
that asks before a pair is forgotten, and the folder field in a pair's own
settings. A long path also used to run past the edge of a dialog instead of
wrapping.

Clearing a drive's cache left the old size on the card behind the dialog
until something else redrew it.

When the engine stopped, the warning said the drives were disconnected while
the cards beside it still said "mounted", with Open folder and Unmount ready
to press. The cards now say "disconnected" and their buttons wait until the
engine is back.

A synced folder whose two sides rclone could no longer line up was stuck for
good: every later run failed with "bisync aborted", and nothing in the window
offered the fresh comparison rclone was asking for. Monti now says what
happened in words and puts the first-sync question back, so the next run
starts from a comparison of both sides — with you choosing which side wins.

A Proton Drive sign-in that ran out reported itself in rclone's own words,
which suggest a command-line flag — no use inside a window. Monti now says
that Proton wants a fresh six-digit code and where to type it: the drive's
settings when the drive is failing to mount, the Two-factor code box when
the sign-in form is the thing on screen.

## v0.9.3 — 2026-08-21

**Monti can put a password on your rclone config, not only ask for one.**
Opening an encrypted config has worked since 0.9.2; settings can now encrypt
one that is not encrypted yet, change that password, or take it off again.
rclone does the encrypting in every case, so the file stays a file rclone
wrote: one Monti locked opens in a terminal, one locked in a terminal opens
here, with the same password either way — byte for byte, trailing spaces
included.

The password never reaches a command line, not even for the moment it takes to
set it. rclone asks for a new password by running a command; Monti answers
that call with its own binary, which prints what it was handed in its
environment and exits.

Taking the password off restarts the engine, and that is not housekeeping. A
daemon that still holds the password writes it back the next time anything
saves the config — a refreshed token is enough — so the file would quietly
come back encrypted, with a password Monti had just been told to forget.
Setting or changing one costs no restart: the running engine is handed the new
password where it stands, and nothing that is mounted notices.

A wrong current password is answered in the dialog, and the file is left
exactly as it was.

## v0.9.2 — 2026-08-20

**A password-protected rclone config now works.** Until now Monti met one by
telling you to open a terminal and take the password off — asking you to
weaken your setup so the app could run, which is the wrong way round. It asks
for the password instead, in a dialog, and hands it to the engine through the
environment. It is kept in memory and never written to disk: someone who
encrypted their config did it so that reading a file would not give up their
remotes, and storing the key beside it would undo exactly that. The engine
holds it while it runs, so the question comes back only after a restart.

A wrong password is answered where you typed it, in your language, and says
which password is meant — the one rclone asks for in a terminal, not one
belonging to a drive inside.

The question is asked once, at the moment something actually needs the
config, and declining it is a state you can leave, not a wall: the drives
page shows a lock with a button, every direct action — mounting, adding a
cloud, starting a sync — brings the dialog back on its own, and the
background keeps quiet. Auto-mounts, drives recorded from the last run and
syncs scheduled for start wait without banners or notifications, and the
moment the password is entered they all run themselves: drives mount,
skipped syncs start, nothing has to be clicked twice. If the password
changes outside Monti, the dialog says the saved one no longer opens the
config and asks for the new one; taking the encryption off is noticed
silently.

**Fixes found by auditing the code against itself.**

Settling a sync conflict could delete the wrong file. The name of a
conflict copy was read from the first `.conflict` in it rather than the
last, so a document someone had named `report.conflict.txt` was itself
listed as a conflict — and answering "keep this" on its copy deleted an
unrelated file called `report`. Both sides now read the suffix from the
end and require what rclone actually writes.

When both sides of a file change in the same second, rclone renames both
copies and no current version is left. "Keep current" was still offered
there, and pressing it on both rows deleted every copy of the file. The
button is now absent when there is nothing to keep, and the backend
refuses that answer as well.

The engine handshake no longer sends its password to whoever happens to
hold the port. Monti picks a free port, lets go of it, and starts rclone;
anything on the machine can take it in between, and the readiness probe
treated any answer as proof. It now confirms through `/proc` that the
process holding the port is the one it started, before a word is said to
it — the check the adoption path already made, now made everywhere.

The sync list could be lost. Two pairs finishing at the same moment wrote
through one shared temporary file, which could leave `sync.json` corrupt,
and a corrupt file was read as "no sync pairs at all" and then written
back. Writers no longer share a name, and an unreadable file is kept aside
and reported instead of being silently accepted.

Two commands ran on the main thread while holding the engine lock, so a
restart with unreachable drives froze the window, the tray and the close
button for as long as the remounts took.

`monti.log` was created world-readable while every file beside it was
0600. A failed mount left the folder read-only. `install.sh` announced
"skipping verification" and installed anyway when the checksums could not
be fetched — it now stops.

**The engine, the release pipeline and the uninstaller.**

A daemon left over from an older Monti was adopted on a pid alone, because
the file it wrote had no start time in it — the middle link of the chain
SECURITY.md describes. Such a file is no longer adopted at all; that launch
starts a fresh engine. An adopted daemon is also checked through `/proc`
before every liveness probe, so one that died mid-session can no longer
hand its port, and the calls carrying passwords, to whatever took it next.
That probe now has a three-second timeout instead of two minutes.

The daemon inherited any `RCLONE_RC_*` variables the person had set. An
`RCLONE_RC_ADDR` among them opens a second remote-control listener on
whatever address it names; those variables are now cleared before rclone
starts.

Explaining a failed start could itself crash, by cutting the log tail at a
byte in the middle of a character. Excluding a cloud folder whose name ends
in a space excluded nothing, because the name was trimmed before the rule
was built. A retry left over from a failed mount could remount a drive
minutes after it was deleted. And when `engine.json` cannot be written at
all, the daemon is no longer left running at exit — nothing would ever find
it again.

Release notes are now taken from the changelog section named after the tag
being released. They used to come from the first `## v` heading, which is
the *previous* release whenever the newest section is still called
Unreleased. A changelog nobody renamed now stops the release instead of
publishing last version's notes under this version's name.

The tag name is passed to the release scripts through the environment
rather than pasted into them, and the four tools that assemble every
AppImage are checked against known checksums — they are fetched from
mutable tags and a moving branch, and a silent change upstream would go
straight into the packages. A failed download used to report success and
skip the fallback.

The uninstaller identified Monti's engine by pid alone, which after a
reboot may belong to anything; it now checks the start time recorded beside
it. It also offered to delete the cache while drives were still mounted,
where "the originals are in your cloud" is exactly what is not yet true of
files still waiting to be uploaded.

**The last of the audit findings, in the window itself.**

A sync whose run Monti lost track of — rclone forgets a finished job after
about a minute — left the pair pinned at "syncing" with no result and no way
to start it again until Monti was restarted. It now gives up after half a
minute of silence and says so.

Starting a sync by hand while the config was locked did nothing at all: the
daemon accepts the job and refuses later, so the password dialog the button
promised never appeared. It appears now, and the sync runs itself once the
config opens.

"Unmount all" from the tray stopped at the first drive that would not come
down and left the rest mounted, reporting the failure as "undefined". Every
drive is now tried, and what actually failed is named.

Unlocking the config restarts the engine, and a fresh engine has no speed
limit — this was the one restart that did not put it back.

Mounting a drive that is already mounted is refused by asking the daemon as
well as by reading /proc/mounts, which cannot name an alias remote at all.

## v0.9.1 — 2026-08-17

Everything below was meant to be v0.9.0. That tag exists and its build never
finished: GitHub answered 429 to the AppImage tooling the bundler downloads
mid-build, on both architectures and both attempts. The tooling is now fetched
before the build, patiently, and kept between runs — nothing about the app
itself changed between the two versions.

**Backblaze B2 and MEGA.** Both sign in from the dialog rather than the
browser: B2 takes a key ID and an application key, MEGA takes the account's
own e-mail and password. Ten free gigabytes at Backblaze and twenty at MEGA,
which makes either a reasonable place to keep a backup drive.

MEGA has no application passwords, so an account with two-factor
authentication cannot be reached this way — the form says so rather than
letting the sign-in fail with something unhelpful.

**Proton Drive**, with two-factor accounts included. The code goes in the last
field, right above Connect, because it is good for thirty seconds; Proton
trades it for a session once and signs Monti in on its own afterwards.

Signing in happens as the drive is added rather than the first time it is
mounted — a one-time code written into a config file is already dead by the
time somebody presses Mount. If it is refused, the half-made drive is removed
instead of waiting in the list to fail later, and Proton's two answers are
told apart: a stale code asks for a fresh one, a bad password says so.

The refusal is shown in the dialog, which stays open with everything still
typed. A code is spent whether it was accepted or not, so that one field is
emptied and handed back the cursor: a second attempt is six digits of work.

**The providers are tested against servers that answer.** rclone can serve the
protocols Monti connects to, so WebDAV, S3 and SFTP now get a real round trip
in the test suite: a server on localhost, the same call the Add-cloud dialog
makes, a mount, a file written through that mount and found on the other side.
Field names for every provider — the B2 and OAuth ones included — are held
against rclone's own list of options, which is the mistake that otherwise
shows up only when somebody signs in.

**A drive's settings stop offering an API key it cannot use.** The Client ID,
Client secret and Re-authorize button showed on every drive, Backblaze and
WebDAV included, where there is no browser sign-in to re-run and the
credentials already sit in the config.

**Koofr**, and Digi Storage with it — the same backend serves both, and any
other service that speaks the Koofr API. It signs in with an application
password rather than the account one, which is the reason it is worth having:
unlike MEGA, a Koofr account with two-factor authentication can be reached, and
the password can be revoked on its own without touching the account.

**Settings is one column now, at every width.** Two columns fitted more on a
wide screen and cost more than they gave: the eye had to pick a side, the short
cards left a hole under the long ones, and which card sat where changed with the
size of the window. One column is read the way a settings page is read — top to
bottom, one thing at a time — and the column is a little wider than the old one
was. Explanations under each setting stop at about sixty characters, the width
a line can be read back from without losing its place.

**The window's header lines up with what is under it.** The logo sat in the far
corner of a wide monitor while the cards started a hand's width to the right;
the bar still spans the window, but its contents keep to the same column the
cards do.

**Storj**, both ways in: an access grant, which is one long string carrying
everything including the encryption passphrase, or the satellite, API key and
passphrase it is made from. The form shows one or the other, never both, so
there is nothing to fill in by mistake.

The passphrase is taken exactly as typed, spaces included — it is not a
password that a server checks but the key the files are encrypted with, and
trimming one would leave a drive that opens nothing.

The console hands out a satellite address and an API key together and no
passphrase at all, which leaves the third field looking like a mistake. It is
the project's own phrase — the one the console asks for before it will show the
files — and the form now says so, because a different one signs in perfectly
well and then shows an empty drive: the names are encrypted too.

A grant that is not a grant is told apart from one that was refused. Storj
reads the string on this computer before it talks to a satellite, so half a
line, or a copy that got wrapped on the way, fails with "invalid access grant
format" — four abbreviations deep, and previously passed through untouched.
It now says what it means and where to get another one.

**Jottacloud**, which signs in like neither of the others: not a form and not
a browser, but a short dialog rclone runs — which kind of account, then a
personal login token from the account's security page, then which device to
use. Monti answers it from the one field the form asks for, and the token is
spent the way Proton's code is: once, to let this computer in, after which
Jottacloud keeps Monti signed in itself. A token that is refused takes its
half-made drive with it.

A refused login token says which mistake it was. Jottacloud answers a token
it does not like in four different voices — a JSON parse error, a base64 one,
a 401, or an empty reply that surfaces as "unexpected EOF" — and three of them
reached the dialog as they were. All four now say the one thing that helps: the
token is good for a single sign-in and a few minutes, so make a fresh one.

**A drive that was refused while being written is no longer left behind.**
Some backends do real work as the section is written rather than when the drive
is first used: Storj trades the satellite, key and passphrase for an access
grant right there. rclone writes what it was given before finding out it does
not work, so a refused Storj drive appeared in the list underneath the error
saying it had not been added — and was still there after a restart. All three
ways of making a drive — a form, a browser, a dialog — now take the section
back out, and a test reads the source to keep it that way.

**A drive that cannot sign in is no longer added.** Writing a password into a
config file checks nothing — rclone signs in the first time the drive is used —
so a mistyped key produced a drive that looked added and failed minutes later
at Mount, by which point the dialog that knew which field was wrong was gone.
The sign-in now happens while the form is still on screen, for Backblaze,
MEGA, Koofr, Proton Drive, WebDAV and SFTP; if it is refused, the half-made
drive is removed and the dialog says so with everything still typed. S3 is left
out on purpose — keys there are routinely scoped to one bucket, and a root
listing would fail for a key that is perfectly good.

**A refused sign-in names the mistake that provider usually makes.** Koofr
refuses the account password — the one it wants is made in Preferences →
Password; Backblaze shows an application key once and never again; MEGA cannot
be reached at all with two-factor authentication on. Each of those is now said
in the refusal itself, next to the provider's own words, instead of leaving
someone to check the fields that were right all along. And Koofr's answer, four
hundred characters of HTTP headers, is cut to the part that means something —
the whole of it stays in engine.log.

**A refused sign-in is readable, and says the right half.** Adding a drive with
a wrong key was told its saved sign-in had expired and to go and sign in again —
in the dialog it was signing in from. The two wordings exist; the one for a
form still on screen simply never won, because the message had already been
explained on its way out of the engine and arrived here finished. Only Google writes
"Error 401"; Backblaze says `Unknown 401 (401 bad_auth_token)` and Proton says
`Invalid access token`, and neither was recognised, so both arrived raw. The
same 401 also means two different things: in front of a form still on screen it
means one of the boxes is wrong — including a password that came with a stray
space on the end — while at a mount it means a sign-in that used to work has
run out. Each moment now says only its own half.

**A password that stopped working can be replaced.** Drive settings gained a
Sign-in row for every drive reached with credentials — WebDAV, S3, Backblaze,
SFTP, MEGA, Proton Drive — showing who is signed in and a way to change it.
Until now the only route back in was deleting the drive, which also threw away
its mount folder, its hidden folders and everything it had cached.

It is the Add-cloud form again, filled in with what is already known and the
secret left blank; blank means "keep the saved one". The new details are tried
before they are kept, and the old ones go back if the provider refuses them —
a typo cannot turn a working drive into a broken one. A drive that was mounted
is mounted again straight away, because rclone signs in when a drive is
mounted and would otherwise go on using what stopped working.

An encrypted drive is left out on purpose: there the password is the key, not
a sign-in, and a new one would not open what the old one locked.

## v0.8.0 — 2026-08-12

**Monti speaks Ukrainian and Russian.** It follows your desktop's language, or
you pick one in Settings — the whole interface, not the menus only: drive
cards, dialogs, notifications and the tray. Sizes and speeds are formatted the
way your language writes them, so a drive reads 15,5 ГБ, and counted phrases
take the right ending — one file, two files, five files are three different
words in both new languages.

Messages that come straight from the engine stay in English. They are rclone's
own words, and the provider's error is what you search for when something
breaks; the Language setting says so rather than leaving you to notice.

**Adding a language needs no code.** A translation is one file of English
sentence → your sentence, and `scripts/check-translations.mjs` says what is
still missing. CONTRIBUTING.md has the details; CI runs the same check, so a
dictionary that lost a placeholder or a plural form cannot land quietly.

## v0.7.5 — 2026-08-12

**Settings reads like a page again on a wide window.** Maximised, the four
groups were laid out in a grid, and a grid lines its cards up in rows: a short
card next to a tall one left a hole underneath it. They now flow into columns
that pack tight and balance themselves, capped at a reading width and centred
— a switch three feet from the sentence explaining it helped nobody. Below
1160 px it is one column, wide enough to keep every setting on one line.

**About stops wrapping paths into three ragged lines.** The engine and config
paths are cut at the front now, the way the drive cards do it, with the whole
path on hover.

## v0.7.4 — 2026-08-12

**The window stops locking up while Monti does its housekeeping.** A command
that Tauri runs synchronously runs on the thread that draws the window, and
sixteen of Monti's did: measuring a drive's cache walks every file in it,
clearing it deletes them, and the window could do nothing at all meanwhile —
buttons included. They now run on a worker thread, where they belong.

Two things people hit that are *not* Monti, written down under
[If something goes wrong](README.md#if-something-goes-wrong) rather than left
to be rediscovered: the title-bar buttons that ignore clicks on Wayland (a
bug one layer down, already fixed upstream in tao 0.36 and waiting for a
Tauri release that carries it), and the file manager freezing for seconds
inside a cloud folder — that is the provider answering "how much space is
free", and on Google Drive through rclone's shared API key it was measured at
17 seconds against 0.3 with an own key.

## v0.7.3 — 2026-08-12

**A drive's folder is no longer a trap when the drive is away.** Save a
document into `~/CloudDrives/gdrive` while Monti is not running and, until
now, nothing objected: the file went to the local disk, never reached the
cloud, and the next mount failed outright — FUSE will not mount over a folder
with anything in it, so one stray file took the drive out of service. The
folder is now left read-only whenever the drive is not mounted, so that save
fails where it can still be acted on. Looking inside it still works, and
Monti opens it up again for the moment of mounting.

**The tray stays a menu, not a second window.** With more than eight drives
it shows the first eight — mounted ones first, since unmounting is what a
click is worth — then *All N drives in Monti…*. The status line counts
(*Engine running · 3 of 50 mounted*), and when several drives are up there is
one **Unmount all** — the thing worth having before undocking or suspending.
A drive still uploading refuses and says so; the rest come down.

**The Arch package installs the tray library.** `libayatana-appindicator` was
an optional dependency, which meant the tray silently did not exist unless the
person knew to install it. The `.deb` and `.rpm` always required it; now the
`PKGBUILD` does too, and the AppImage carries its own copy.

## v0.7.2 — 2026-08-12

**Starting with the session no longer opens a window.** *Start Monti on login*
existed to get your drives up, and instead it put a window in front of whatever
you were about to do. The autostart entry now runs Monti with `--hidden`: the
drives mount, the window stays closed. Opening it afterwards is the tray icon,
or simply starting Monti again — the second launch shows the window of the one
already running, as it always did.

**A second Monti no longer loses the engine's mount list.** Two instances that
overlap for a moment — one starting as another quits — wrote the engine file
through the same temporary name, and whichever renamed second found it gone:
`failed to save engine.json: No such file or directory`, leaving a stale list
of mounts behind. The temporary name now carries the process id.

## v0.7.1 — 2026-08-11

**Paths read the right way round again.** A drive card shows its folder
truncated from the left, so the end — the part that says which folder it is —
always survives. The trick that does the truncating also dragged the leading
`/` to the other end, so `/home/you/CloudDrives/gdrive` came out as
`home/you/CloudDrives/gdrive/`. Same for file names in the transfer list.

## v0.7.0 — 2026-08-11

**Choose which folders a drive carries.** A cloud with 2 TB in it does not
belong on a laptop. Drive settings and sync settings now open a picker of the
cloud's own folders; unticked ones are left out — the mount does not show
them, the sync does not compare them, and the cloud keeps them untouched.

Changing the folders of a pair that already syncs sends it through the first
run again, on purpose: bisync compares each run against its own listing from
last time, so folders that vanish behind a new filter read as deletions —
and answering Monti's delete question would then wipe them from the cloud.
The first run rebuilds the listing instead, and never deletes.

**Encrypted drives.** A new kind of drive that lives inside one you already
have, encrypting file contents *and names* before they leave this computer.
Use it like any other drive: mount it, sync with it, leave folders out of it.
There is no password recovery, which the dialog says before it lets you
create one, and rclone stores that password obscured — reversible — in its
config file, which the dialog also says.

**The tray finally says something.** Whether the engine is running, and one
click to mount or unmount each drive without opening the window.

**Errors in words that mean something.** "googleapi: Error 403: The user's
Drive storage quota has been exceeded., storageQuotaExceeded" now leads with
"the cloud is full", a rate limit says so instead of looking like the same
error, an expired sign-in points at Re-authorize, and an unreachable provider
says that. The provider's own sentence is kept underneath — a bug report
needs it, and a wrong guess must not hide the truth.

**Also:** a **Browse…** button beside the two path fields; **Share a file**
on drives whose provider makes links (absent on those that do not); the first
sync says how much it will download and how much room is left before it
starts; and a drive mounted by Monti no longer shows as "not mounted" when
rclone reports it under a path instead of a name.

## v0.6.0 — 2026-08-11

**Synced folders.** A new Sync screen keeps a folder on this computer and a
folder in the cloud the same, in both directions — the arrangement people
install Dropbox for. It is the other half of what a mounted drive does: a
mount is the whole cloud with nothing on disk and nothing without a network; a
synced folder is a real copy that works on a train and catches up afterwards.

The hard parts are the ones this is careful about:

- **The first sync asks.** It is the only run that can overwrite a file with
  the other side's version, so Monti asks which side wins instead of guessing.
- **A conflict never deletes.** When the same file changed in both places the
  newer one keeps the name and the other is kept beside it, and the pair's card
  offers three plain answers: keep this one, keep that one, keep both.
- **A deletion asks too.** Removing a file locally removes it from the cloud on
  the next sync, so Monti says how many files are about to go and waits — once,
  or for good, per folder.
- **No promises about the background.** Syncing runs while Monti runs. Pairs
  can sync on start, every 15 minutes or every hour, and the screen says
  plainly that a closed Monti syncs nothing.

## v0.5.2 — 2026-08-11

**arm64 builds.** Every release now carries an AppImage, `.deb` and `.rpm` for
ARM machines as well, built on an ARM runner rather than cross-compiled, and
launched on Debian 12, Ubuntu 24.04 and Fedora 42 before publishing. The
install script picks the file matching your machine.

**A package for the AUR.** `packaging/aur/PKGBUILD` builds `monti-bin` from the
release `.deb`; see [packaging/](packaging/) for publishing it.

**Flatpak: ruled out, with the reasons written down.** A mount made inside a
sandbox is invisible to the file manager outside it, which is the one thing
Monti exists to do.

## v0.5.1 — 2026-08-10

**Light or dark, your choice.** Monti already followed the desktop's setting;
Settings → Appearance can now override it in either direction, and the choice
is remembered.

**Drive cards line up.** A drive with an extra badge — "own key", "read-only" —
used to push its path, quota and buttons out of step with the card beside it.
Every card is now built from the same rows, and the buttons sit on one line
across the whole row.

**The window uses the window.** On a large screen the page stopped at laptop
width and left two thirds of the monitor empty; cards now flow into as many
columns as fit. Settings are laid out in columns too, instead of one long
scroll.

**Dialogs behave.** They fit into a short window and scroll inside themselves
instead of having their buttons cut off, and clicking beside a dialog closes
it — with the same cleanup Escape does, so a browser sign-in in progress is
stopped properly.

**Fixes:** the quota bar had no track and transfer rows drew their separator in
the text colour (a stylesheet variable that was never defined), and the
dropdowns in Settings were raw system widgets — white boxes in a dark window.

## v0.5.0 — 2026-08-10

**Every drive shows how full the cloud is.** A bar and a line — "127 GB of
916 GB used in the cloud" — read straight from the provider, so you learn
you are out of space in Monti rather than from a failed upload.

**Monti warns before the disk fills up.** Mounted drives cache what you open;
when free space on this computer drops below 2 GB, a banner says so and points
at the cache limits.

**Speed limit.** Settings → Transfers caps how fast Monti uploads and
downloads, so a big transfer does not take the whole connection. The limit is
applied immediately and put back after every engine restart — rclone keeps it
only in memory, so it would otherwise vanish silently.

**Recent transfers.** The same screen lists what the engine has moved since it
started, with sizes, and marks failures.

**Desktop notifications for the two things you cannot see from another
window**: the engine stopping and the disk running out. Switch them off in
Settings. A machine with no notification daemon at all — a bare window manager
without dunst or mako — is not a problem: the message is always in the window
too, and the reason is written to the log.

**Monti notices when a drive disappears.** Something unmounts your folder
outside Monti — `fusermount -u`, a mount that dies — and the engine still
reports it as mounted, so the drive looked fine while the folder was empty.
Monti now asks the kernel, says which drive went, and offers to mount it back.

**Auto-mounted drives survive a slow network.** Starting at login used to mean
racing NetworkManager: the cloud was unreachable for a few seconds, the mount
failed, and that was that. Monti now retries for about four minutes and says
what it is doing.

**`--version` and `--help`.** They print a line and exit instead of opening a
window, which is what a bug report needs.

**The README explains the manual install** for anyone who would rather not
pipe a script into bash — download, verify the checksum, run.

## v0.4.6 — 2026-08-10

**Every release is now launched on other distributions before it ships.** The
blank window in v0.4.3 and v0.4.4 was found by a user, twice, because nothing
in the build ever started the app anywhere except the machine that compiled
it. Releases now run the finished AppImage on Debian 12, Ubuntu 24.04,
Fedora 42 and Arch, take a screenshot in each, and refuse to publish if the
window is blank — a drawn interface has hundreds of distinct colours, an empty
one has two, so the check needs no eyes.

**No host library can be bundled by accident again.** Instead of removing the
one library that caused the last failure, the build now strips every library
that must come from the host — the vendored AppImage community list — and
fails if any survives into the image.

**The installer checks before it installs.** It compares your glibc against
the 2.35 the packages need and looks for the system libraries the AppImage
expects, so an unsupported system produces a sentence explaining that instead
of `error while loading shared libraries` — or, from a menu launcher, silence.

Verified on Debian 11 (correctly refused), Debian 12, Ubuntu 24.04, Fedora 42
and Arch, running the published build in a container of each distribution.

## v0.4.5 — 2026-08-09

**The real fix for the blank AppImage window.** v0.4.4 addressed a different
cause and did not help the person who reported it, so here is what was actually
happening: the AppImage shipped its own `libwayland-client` from the build
machine (Ubuntu 22.04, wayland 1.20) and put it ahead of the system's. Mesa's
EGL driver imports three symbols added in wayland 1.23 —
`wl_display_create_queue_with_name`, `wl_display_dispatch_queue_timeout`,
`wl_fixes_interface` — so on any host with a current Mesa, `eglInitialize`
failed, WebKit aborted with `EGL_BAD_PARAMETER`, and the window came up white.
Nothing the user could set worked around it, because no WebKit option can
supply a missing symbol.

The library is no longer bundled — every desktop that can run a GTK app already
has it — and the release build fails if it ever comes back.

**Monti now logs from its first line**, with version, session type and display
server. The blank-window reports had empty log folders, because the log only
started once something touched a drive.

Root-caused from a Manjaro user's report; reproduced locally by forcing the
same EGL path, and the repacked build verified in the environment that failed.

## v0.4.4 — 2026-08-09

**Fixes a blank window on many Linux setups.** WebKitGTK renders through DMABUF
by default, and where that path cannot create an EGL display — NVIDIA's
proprietary driver, hybrid graphics, virtual machines, some Mesa builds — it
does not fall back: it prints `Could not create default EGL display:
EGL_BAD_PARAMETER` and the window comes up white, or the process aborts. Monti
now selects software compositing before the webview starts, which costs nothing
worth measuring for a page of static cards. Set
`WEBKIT_DISABLE_DMABUF_RENDERER=0` to ask for the accelerated path back.

Reported by a Manjaro user on a fresh install.

Also: a troubleshooting section in the README covering blank windows, a missing
tray icon, and drives mounted outside Monti.

## v0.4.3 — 2026-08-09

**Folders and links open again.** Two separate faults, both reported by a user
on KDE Plasma 6:

- *Open config folder* failed everywhere with "Not allowed to open path" — the
  permission scope did not cover hidden directories like `~/.config/rclone`.
- Folders and links did nothing at all in AppImage builds: the bundle ships
  `xdg-open` 1.1.3 and puts its own `bin` first on `PATH`, and that version's
  KDE branch knows session versions 4 and 5 only. On Plasma 6 it matched
  nothing, ran no command and reported success — so failure was silent.

Both now go through Monti's own commands, which run the system `xdg-open` with
the AppImage's entries stripped from `PATH`. Folders open only as directories
and links only over `https`, so neither can be turned into "execute this".

**Cache you can see and control.** A mount's disk cache growing until the disk
is full is the oldest complaint about rclone mounts, and Monti forces full
caching so apps can save files in place. So:

- every drive gets a cache limit by default — a tenth of the free space, kept
  between 1 and 20 GB — instead of rclone's unbounded default;
- each drive card shows how much it has cached;
- drive settings show the size and offer **Clear cache** (refused while the
  drive is mounted, since rclone is using those files);
- Settings gained a **Storage** section: cached total, free space, the default
  limit, and a warning when the disk is nearly gone.

**Dialogs that belong to the app.** Confirmations were drawn by the system with
a "JavaScript - tauri://localhost" title, which reads as an error exactly when
someone is deciding on something irreversible. They are now Monti's own dialogs:
the safe answer holds focus, Esc cancels, and destructive buttons are marked.

Removing a drive asks once instead of twice — the dialog lists what will happen,
including the mount folder it deletes (previously silent), and clearing the
cache is a checkbox in the same dialog rather than a question asked afterwards.

**Also:** removed the `tauri-plugin-opener` dependency; project documentation
for contributors (`CONTRIBUTING.md`, `SECURITY.md`, issue and pull-request
templates); a rewritten README with screenshots.

## v0.4.2 — 2026-08-08

- The daemon-identity check now covers IPv6 sockets and decides ownership from
  the process's own file descriptors, with a test proving a bystander process is
  never mistaken for ours.

## v0.4.1 — 2026-08-07

- Removing a cloud now also removes the empty mount folder it created, and
  `~/CloudDrives` itself once the last drive is gone.
- The release workflow deletes superseded releases and their tags, keeping one
  current release.

## v0.4.0 — 2026-08-07

The stabilization release: the architectural work behind everything above.

- Configuration and OAuth moved to rclone's API state machine — no engine
  restart when adding a cloud, so other drives are never dropped mid-setup, and
  no secrets in the process list.
- The engine survives quitting Monti, and is re-adopted on the next start only
  after matching pid, process start time and ownership of its port.
- Health check with one-click recovery that restores every mount with its exact
  options.
- Uploads are checked before unmounting and before quitting.
- Client secrets no longer reach the interface; the engine state file is `0600`
  from creation.
- The rclone download is verified against the official checksums and installed
  atomically, with progress.
- One-command installer with checksum verification and a complete uninstall.
