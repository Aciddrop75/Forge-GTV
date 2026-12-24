# Changelog

## 3.9.7 — 2026-12-24
**The bot updates itself from the GitHub Releases page**, like the Echelon rebuild does. Install this version by hand once
(Part 10 of the install guide); later versions then arrive by themselves.
- **Behaviour change — on by default.** A minute after start-up and every 6 hours the bot asks GitHub for the newest release.
  When it is newer, it downloads this system's installer and the release's `SHA256SUMS` file, refuses the file if the
  checksum differs, runs it once (`version`) to see that it starts and is the version it says, puts it in
  `releases/<version>/`, points `current` at it and restarts into it. It waits until no broadcast is running (a restart ends
  them and they are not started again by themselves) and looks again every 10 minutes. The config, data and logs in
  `shared/` are not touched; the three versions before stay for `forge-gtv rollback`.
- **Settings → Updates** in the panel: the installed and the newest version, the release notes, **Check now**, **Update now**
  and two switches, "look by itself" and "install by itself". They are kept in `shared/data/updates.json`, not in
  `config.json`, so rolling back to an older version still reads its config.
- **`forge-gtv update`** installs the newest release from the command line; `forge-gtv update --check` only says whether
  there is one.
- Only an installed Linux copy whose `releases/` folder the bot's account may write replaces itself: the per-user install
  (Option A). An install made with `sudo` (Option B, root owns `releases/`) shows the update and the command to run with
  sudo. On Windows the panel shows and links the new release, and it is installed with the installer as before.
- Downloads come only from this repository's release files over HTTPS, with no new dependencies (`reqwest` was already
  used by the Discord library).

**Also in this release**
- Dependencies updated to their newest compatible releases (for example tokio 1.55.0, rustls 0.23.49, hyper-util 0.1.22,
  russh 0.66.2); `cargo audit` reports nothing.
- README: "A look inside", with previews of the Discord posts.

## 3.9.6 — 2026-12-10
Fixes for what the bot log showed (the spectator video recovering from drop-offs, log noise), less network traffic to the
game server and to Discord, and two security fixes. Nothing to change in the configuration. (3.9.5 was not published as a
release: its changes, listed below, ship in this one.)

Less network traffic to the game server and to Discord, so the bot never adds load or packet loss to a busy server. Nothing
viewers see changes, apart from two small things marked **Behaviour change**.

**Game server**
- **One status query per server, however many channels follow it.** Every broadcast asked the server for its status on its
  own, so a server shown in two channels got twice the `getstatus` packets; `/gtv rcon` player suggestions sent one more at
  every key press. A recent answer is now shared, and callers asking at the same moment wait for the one query on its way.
- **Behaviour change — new servers are asked every 2 s instead of every second** (`poll_interval`, default 2). The scoreboard
  is redrawn at most every 4 s, so the extra answers were never shown. Existing servers keep the interval in their settings;
  set it to 2 in the panel to get the saving.
- **An empty server is asked every 5 s** (new setting `idle_poll_interval`, "Poll interval when empty" in the panel).
- **A server that does not answer is asked less and less often** (2, 4, 8, 16 s, then every 20 s) instead of every second, so a
  server that is down or restarting is not kept busy by the bot. The first miss is retried at the normal pace.
- **The spectator video's game client sends fewer packets**: 15 a second (`cl_maxpackets 15`) with no duplicates
  (`cl_packetdup 0`) instead of one per frame plus a copy. It only watches, so the picture is the same; both can be changed in
  `extra_client_args`.
- **A `games.log` on another machine (SFTP) is looked at once a second instead of twice**, and only the new bytes are asked
  for, which saves a round trip per read.

**Discord**
- **Behaviour change — a scoreboard where only the pings changed is not sent again at once**; it waits for the regular refresh,
  which is now every 30 s (was 20 s). Scores, players, the map and everything else still show within 4 s. Before, any player
  on the server meant an edit every 4 s, since pings move on every query.

**From the bot log (3.3.0 to 3.9.3)**
- **A spectator that drops off the server is started again at once.** The bot used to send the dropped client `reconnect` and
  wait 70 s; in the log that never brought it back (9 times out of 9), while the restart that followed had it on the server
  within about 10 s. Viewers now lose about 30 s of picture instead of about 90 s.
- **A server that keeps letting the spectator go gets a pause, and one clear warning.** On 6 December the ctf spectator was
  dropped about 40 s after every join for 12 minutes and restarted every 2 minutes, with no reason given. After three
  drop-offs in a row within 5 minutes of joining the bot now waits longer between tries (3, 6, 12, then 15 min) and says once
  what to look for on the game server (idle kick, an auth or anti-cheat mod, a name filter, a second client with the same name).
- **No camera, team or spectate-key commands to a client that is not on the server.** They only showed up as
  `Unknown command "follow"` / `"team"` / `"ut_weaptoggle"` in its console, and those lines pushed out the line that said why it
  left. That noise is also left out of the client output the bot reports.
- **`/gtv rcon` asks for the player list once more before saying the server did not answer** (two `slap`s in the log failed
  that way). Only the read-only `status` is repeated, never the command itself.
- **No "Failed to cleanly shutdown shard" warnings** when the bot stops or reconnects after Discord refused the connection,
  and Discord's routine gateway reconnects (`Unknown unclean close 1001`, "CloudFlare WebSocket proxy restarting") are no
  longer logged as warnings. Real gateway errors still are.
- The rest of the log needs no change: the Discord update failures (HTTP errors, 500/503, "Could not decode json") are
  Discord-side and are already retried and summarised; "Disallowed gateway intents" was fixed in 3.5.1 with the fallback
  without chat relay; the "wrong password" lines are sign-in attempts from this computer.

**Security**
- **The video's server password is no longer on the game client's command line**, where any account on the machine could
  read it with `ps`. It is written to the client's boot config, created owner-only (0600), with quotes and line breaks removed.
- **The Discord-to-game chat relay sends at most one line a second per server.** Servers built on ioquake3 answer only about one
  status or rcon packet a second from one address after a short burst; a busy Discord channel could use that up, and then the
  scoreboard's status queries and `/gtv rcon` went unanswered. The per-person list of the relay no longer grows forever.
- `serde` 1.0.229 (yanked) updated to 1.0.230; `cargo audit` reports nothing.

## 3.9.5 — 2026-12-07
A review for security and for up-to-date Rust, plus a rewrite of the install guides. Nothing here changes how the bot looks or
what it does for viewers; two things behave differently and are marked **Behaviour change**.

**Security**
- **Nothing the bot posts can ping anyone.** Player, map and server names come from the game; a player called `@everyone` (or a
  name written as a link or a `<@user>` mention) could have been turned into a real mention or a clickable link in the
  scoreboard, the kill feed or a `/gtv` answer. Every message now carries an empty "allowed mentions" list, and the text
  escaping also covers `[`, `]`, `(`, `)`, `<` and `@` (an `@` gets an invisible zero-width space after it). A name with a
  backtick can no longer end a code block early.
- **Behaviour change — the local-only admin panel checks the address it was opened with.** A web page could make its own name
  point at `127.0.0.1` ("DNS rebinding") and then talk to a panel that trusts "it comes from this computer". While remote access is
  off the panel now answers only to `127.0.0.1`, `localhost` and `[::1]` (any port) and refuses other names with a short message.
  Switch remote access on in the panel (or `forge-gtv admin-access remote`) to reach it by another name or address, as before.
- **Secrets are private from the first byte.** The configuration (Discord token, rcon passwords) and its `.bak` copy were written
  with the default permissions and tightened afterwards. They are now created with owner-only permissions (0600), and an old or
  planted file or link at the temporary name is removed rather than written through.
- **The two web servers are harder to tie up.** The panel and the player are served by a small accept loop with a 15-second limit
  for the request headers, at most 32 (panel) and 400 (player) connections at once, HTTP/1.1 only. A client that opens a
  connection and says nothing no longer holds it forever.
- **The player page carries a Content-Security-Policy**: its own script and the video it plays, pictures from anywhere (a clan
  logo may live on another site), nothing else. A second line of defence should a name from the game ever reach the page
  unescaped.
- A line break in the spectator's name can no longer start a second console command in the video client.
- An rcon answer is read to at most 256 KB (a real `status` is a few KB).
- The service file written by the installer quotes folders with spaces, `%` and `$` correctly and sets `NoNewPrivileges=yes`.
- **The admin password can be given as `FORGE_GTV_PASSWORD`** (for `install`, `reset-admin-password` and `admin-access remote`). A password
  typed after `--password` shows in the process list and the shell history; an environment variable does not. The guides now use it.

**Up to date**
- Built and tested with Rust 1.97; the minimum is now stated in `Cargo.toml` (`rust-version = "1.89"`, needed by the new
  dependencies). CI builds with the current stable toolchain.
- Dependencies updated: `russh` 0.66.1 and `russh-sftp` 4.0.0, and the rest of the lock file to the newest compatible versions
  (for example `zip` 9.9.0, `clap` 4.6.10, `hyper` 1.13.1, `rustls` 0.23.48). `hyper-util` is a direct dependency now (the accept loop above).
- **`chrono` is gone** — it was only used to print two time stamps; they are now computed from the Unix time with a few lines in
  `util.rs`. That also removes the "chrono is unmaintained" notice from `cargo audit`; the lock file went from 333 to 308 distinct crates.
- GitHub Actions: `actions/checkout` v6. The upload/download-artifact actions stay at their current versions.
- The video check in the panel no longer says the player loads hls.js from another site: it has not done that since the library
  was bundled in the program.

**Documentation**
- `INSTALL-LINUX.md` and `INSTALL-WINDOWS.md` rewritten step by step with a check after each step, the exact words on every
  screen, what each message means and a troubleshooting table; the Discord and network steps have diagrams. The pictures of the
  panel and of the Linux terminal are real output of this version; the Windows terminal pictures are drawings (they are labelled).
- Corrected statements in the guides: the name of the checksum file for each system, the minimum Linux (glibc 2.35) for the
  installer built on GitHub, where the invite link appears (only after "Check token"), the permissions the invite asks for, and that
  `g_logsync` is `2` for UrT 4.1/4.2 (some hosts use `1`).
- `GITHUB-GUIDE.md`, `BUILDING.md`, `README.md` and `SECURITY.md` brought in line with the above; `THIRD-PARTY-NOTICES.md`
  regenerated from the real dependency tree.
- New helper scripts in `tools/` that make the guides' pictures from a real throw-away instance (`panel_shots.js`, `capture_cli.py`,
  `term_shots.js`, `diagram_shots.js`).

## 3.9.4 — 2026-11-28
Less lag. Where it came from, and what was done about it (the video's own anti-ghosting delay is the one lag that stays: it is
the setting you chose, and nothing here shortens it):
- **Game events reach the Discord feed sooner.** A kill that came shortly after the previous feed update used to wait for the
  next 3-second slot, on top of the half-second the log was looked at: measured 2.6 s from the line being written to the post
  showing it (about 0.5 s when nothing had just been sent). Now: the log is looked at every 0.2 s (local files; a file on another
  machine over SFTP is still looked at every 0.5 s, each look costs a network round trip), the feed may change every 1.5 s, and the
  result is **1.1 s at worst, about 0.5 s typically**. A new test measures this (`event_reaches_the_feed_post_quickly`).
- **A slow Discord call no longer holds the other things up.** The scoreboard and the feed were updated one after the other in one
  loop that also applied the due events, so one slow or rate-limited call delayed everything behind it. The two posts are now
  updated side by side and the due events are applied on their own timer.
- **An unchanged scoreboard is not sent again.** An idle or unreachable server was redrawn every 5 seconds for nothing, using up
  Discord's edit allowance for the channel (about 5 per 5 seconds, shared by both posts). Now it is sent when something changed, and
  every 20 seconds anyway (its time stamp shows it is alive). The scoreboard may change every 4 s (was 5 s). A new test checks it.
- **Server queries no longer look the address up every time.** A server given as a host name (not an IP address) was looked up
  again for every status poll and every rcon command; a slow name server held each one back. The address is now kept for five
  minutes, and looked up again at once after a failed query. The default poll interval for new servers is 1 s (was 2 s; servers
  you already set up keep their value; the lowest allowed is still 1 s).
- **The web player stays close to live.** It started three segments behind the newest one and never skipped ahead by itself, so
  after a stall, or a browser tab left in the background (browsers slow those down), the picture stayed that far behind for good.
  Now it starts two segments behind, buffers less, and jumps back to the live edge when it has drifted more than 8 seconds
  (also when you come back to the tab). With a 2-second segment that is about 4 s behind the delayed edge instead of 6 s.
- The list of status snapshots is searched by halving instead of walking it, several times a second (a small saving).
- **Dependency fix (RUSTSEC-2026-0620).** `curve25519-dalek` 5.0.0 has a scalar multiplication bug in its AVX-512 code, found by the
  dependency check (the "audit" job) on 2026-11-29. The bot uses it only for SSH/SFTP key handling (`russh`). Updated to 5.1.0, the
  patched version; nothing else in the lock file changed. `cargo audit` is clean again (apart from the "chrono is unmaintained"
  notice, for which there is no fixed version).
- Checked and left as they are: the video encoder settings (x264 `veryfast` with `zerolatency`, 2-second segments with a
  keyframe at each), the segment and playlist serving, the camera director. If the picture itself stutters or falls behind, that is
  almost always the machine: the game client draws in software and x264 encodes on the same CPU. Lower `fps` or the size, use
  `x264_preset` `ultrafast`, or a GPU encoder (panel → Video → GPU test).

## 3.9.3 — 2026-11-28
Changes from reviewing a real bot log (11 days, three servers):
- **The reason the spectator cannot get onto a server is now in the log, in words.** The client writes its own console log line
  by line (`logfile 2` → `stream/<server>/home/q3ut4/qconsole.log`); before, what it printed was buffered and lost when it was
  restarted, so the log only ever showed the list of `.pk3` files. The bot now shows the client's last real lines (without the
  `.pk3` list) and names the cause when it recognises it: server full, banned, wrong password, different game version, missing map
  files, kicked, timed out, or the server not answering.
- **No more restarting the client every two minutes for hours.** When the spectator cannot get on, the wait before the next try
  doubles each time (1.5 → 3 → 6 → 12 → 15 minutes), the full report is logged once (and again only if the reason changes), and the
  bot logs when the spectator is back on. (The log showed one server retried about 350 times over 11 hours.)
- **Game sound is checked for real.** Once the client has joined, the bot looks whether the game actually plays into its sound sink
  and logs either `the game is playing into … - the video carries its sound` or that it is NOT, with what the client said about its
  sound start-up and what to check.
- **Discord's passing hiccups no longer flood the log.** "Error while sending HTTP request", "Could not decode json", 500/503 and
  similar are reported at most once every 10 minutes per broadcast, labelled as temporary, with a count, and the bot says when updates
  go through again. A kill-feed update that failed is now sent again (before, it could be skipped until the next kill).
- **A clean stop is quiet.** When the bot is stopped, its game client, Xvfb and ffmpeg ending is no longer logged as a crash with
  "restarting in 2s". The systemd service now uses `KillMode=mixed`, so the bot stops its own programs instead of systemd killing them
  first (takes effect when the service file is rewritten by the installer).
- **From the client log that came with the report** (ctf, 66 client starts):
  - The spectator was often **dropped right after loading the map**, with no message - 52 times, almost only when loading took 15
    seconds or more (loads under 15 s stayed on). Loads are slow there because the client renders in software (llvmpipe) and sees
    93,260 files in the server's `.pk3`s. When the spectator drops off after having been on, the bot now sends it `reconnect` after
    20 seconds (much quicker than starting the client again) and only restarts it if that does not work.
  - The client took its local network port from the **game servers' range**: 27960-27965 were taken by the servers on the same
    machine and it sat on 27966 - a port a restarting server could then not get back. Each video's client now gets its own port
    (29000 + its display number, e.g. 29092), unless you set one yourself.
  - The client started its sound with SDL's `dummy` driver (that server's sound was set to *No sound*). The game-sound check now names
    the driver the client used and says plainly when it is one that plays nothing.
- Security: `url` 2.5.9 (RUSTSEC-2026-0592, a stack overflow on nested `blob:` addresses; found by the weekly dependency check).
- Tests: 219 pass on Linux (new: the client's own port, reading its sound driver, join reasons, the client log without the .pk3 list, the client log setting, counting playback on the
  sink, temporary Discord errors, the service file); the real sound run also checks that the game's playback stream is seen on the sink.

## 3.9.2 — 2026-11-17
- **No sound on the video: the cause is now in the log, and the game is pointed at its sound output more firmly.**
  - Every video start now says what it does with sound: `sound: off (a silent track) - to hear the game choose Servers > edit >
    video > Sound on the video > Game sound`, `game sound: recording the sink …`, or why it could not. (In the log that came with this
    report, the 3.9.0 runs had sound **off** for the server: the setting is per server and starts as *No sound*.)
  - With game sound on, the client is started with `s_initsound 1` and with "mute when not focused/minimised" off (on a virtual
    screen it is never the focused window), its SDL is told to use PulseAudio (the right driver name for SDL 1.2 or SDL 2, read from
    the program file), and OpenAL is told the same.
  - When the bot runs as a system service there is no `XDG_RUNTIME_DIR`; the bot now gives the sound server, pactl, ffmpeg and
    the client one private folder in its home (`~/.forge-gtv-runtime`) so they all find the same sound server. Tested: no runtime
    folder and no sound server running → the bot starts PulseAudio itself and the tone reaches the video.
- Tests: 212 pass on Linux. **Not tested:** a real Urban Terror client's sound.

## 3.9.1 — 2026-11-17
- **Fix: the Windows test run failed** (`the_sound_check_needs_login_and_never_runs_a_program_named_in_the_request`, seen in the
  GitHub *ci* Windows job). GitHub's Windows machines have no ffmpeg, and the panel's sound-device check answered that with an
  error instead of a message. It now always answers normally and says in its note that ffmpeg is missing (with the fix), which
  is also friendlier in the panel; the test checks the same on Linux and Windows.
- GitHub workflows use the Node.js 24 versions of the GitHub actions (`checkout@v5`, `upload-artifact@v6`, `download-artifact@v7`),
  which removes the "Node.js 20 is deprecated" warning.

## 3.9.0 — 2026-11-17
- **Game sound on the video.** *Servers → edit → video → Sound on the video → Game sound* puts what the spectator hears (shots,
  hits, radio calls) on the stream. **Linux:** the bot gives each server its own private PulseAudio sink when its video starts
  (starting PulseAudio for its own account if none is running), points the game client at it (`PULSE_SINK`), records the sink's
  monitor with ffmpeg (kept in step with the picture), and removes the sink when the video stops. Nothing is played aloud, no sound
  card is needed, servers never mix. If sound cannot be set up the video still starts, silent, and the log says why. **Windows**
  (experimental, untested): ffmpeg records a sound device you pick (*List sound devices*), e.g. Stereo Mix or a virtual cable. The
  panel's *Check this machine*, the stream test and the configuration check say what is missing. `install-video-deps` now offers
  PulseAudio. New config: `spectator.audio` = `silent` | `game` | `pulse`, `spectator.audio_device` (Windows). Older configs stay silent.
- **Security.**
  - Admin password: stored with 600,000 SHA-256 rounds (was 60,000) and the round count is kept with it; a password stored by an
    older version still signs in and is stored again with the new count at the next sign-in. Doctored hashes are refused.
  - Wrong-password limits are now **per address** (8 a minute, 40 overall) so someone guessing from elsewhere cannot lock the owner
    out; every wrong password is logged with its address.
  - The panel sends a Content-Security-Policy, refuses to be framed (click-jacking), `nosniff`, `no-referrer`, `no-store`.
  - Video player: the access key from the Discord link is moved into an `HttpOnly` cookie (marked `Secure` behind an HTTPS proxy)
    and the browser is redirected to the same page without it, so it does not stay in the address bar, history or copied links;
    the player sends `no-referrer` and `nosniff`. Switching the player on without a key now makes one, and the configuration
    check warns about video with no key.
  - Dependencies: `russh` 0.65.2 brings `rsa` 0.10.0 (fixes RUSTSEC "Marvin" timing advisory in the rc version used before). A new CI
    job runs `cargo audit` on every push and weekly; the only remaining advisories are in the older `rustls` that serenity 0.12.5
    (the newest Discord library release) uses for its gateway connection, reviewed and listed with reasons in `.cargo/audit.toml`.
  - `SECURITY.md` has a hardening checklist for people who run the bot.
- **Clean-up:** `cargo clippy` is clean for the program (collapsed conditions, derived defaults, type aliases, an identical-branch
  `if` removed); the game-sound code lives in its own module.
- Tests: 211 pass on Linux, including a real end-to-end sound run (real Xvfb + real ffmpeg + a stand-in game playing a tone into the
  bot's PulseAudio sink: the finished video segment carries the tone). **Not tested:** a real Urban Terror client's sound, anything
  on Windows, real Discord.

## 3.8.0 — 2026-11-10
- **Choose the people who may use `/gtv rcon`.** Besides the admin role, individual Discord people can now be selected (*Settings → Rcon
  commands from Discord → People*). Someone may use the commands when they are on that list **or** hold a chosen role; the list and the
  role are both optional, and one person alone is enough to switch the command on. Add a person by their **Discord user id** (the panel
  looks the name up and shows it, so a wrong number is noticed) or **search by name** (this needs the bot's *Server Members Intent*
  switched on in the Discord Developer Portal; without it the panel says so, and adding by id still works). The list can only be
  changed in the password-protected panel, never from Discord. New config field `discord.rcon_users` (user ids); the configuration check
  names an entry that is not a number, and a server with rcon switched on but nobody chosen (no role, no person).
- Tests: 198 pass on Linux (new: people-only access, people plus role, nobody else, non-numbers never match, the panel saves the list and
  refuses typos in words, the lookups explain a missing bot). The new section was driven in headless Chromium (typo refused, id added,
  name search explained without a bot, remove, save, survives a reload). **Not tried:** the name lookup and name search against real
  Discord (user lookup by id, member search, the Server Members Intent), and `/gtv rcon` itself on a real Discord server.

## 3.7.0 — 2026-11-09
- **Choose which game server an rcon command goes to.** With two or more servers that have rcon switched on (switch ticked **and**
  password entered), `/gtv rcon cyclemap | slap | kick | bigtext | ban` now starts with a **required `server` drop-down** that lists
  exactly those servers (name and display name); the command cannot be sent without choosing one. With a single server there is
  nothing to choose. Beyond Discord's 25-choice limit the field falls back to a typed one with suggestions. The player suggestions
  follow the server you picked. The drop-down is rebuilt in Discord by itself when you switch a server on or off, or rename it.
  Not tried on a real Discord server.
- Tests: 196 pass on Linux (new: the drop-down is first and required with 2+ servers, absent with one, typed beyond 25, lists only
  servers that can take rcon).

## 3.6.1 — 2026-11-08
- **The admin commands are now `/gtv rcon <action>`:** type `/gtv`, choose **rcon**, then `cyclemap`, `slap`, `kick`, `bigtext` or `ban`
  (for example `/gtv rcon slap player:Bob`). It is a group inside `/gtv`; the separate `/rcon` command is gone (the bot replaces its
  command list on start, so the old one disappears by itself). Nothing else about it changed: same five actions, same role-only access,
  same safeguards. **While it is on, `/gtv` is no longer hidden from people without Manage Server** (otherwise the admin role could not
  see it); every other `/gtv` sub-command still refuses them when used. You can hide `/gtv` again from anyone in *Server Settings →
  Integrations → this bot*. Not tried on a real Discord server.
- **Make a release from the source on GitHub, by anyone:** the *release* workflow can now be started from the Actions tab (*Run workflow*,
  with a tag such as `v3.6.1`) and one final job creates the Release from the Linux and Windows builds. New `BUILDING.md` explains it
  and compiling on your own computer. `build-windows.ps1` also builds before testing now.
- **The release workflow builds the installer before running the tests**, and a failing Windows test no longer stops the Windows `.exe` from
  being uploaded (Linux tests still must pass).
- **Windows build no longer needs NASM.** The SSH/SFTP library (russh) used the `aws-lc` crypto backend, which on Windows requires
  the NASM assembler to be installed. It now uses the `ring` backend that the rest of the bot already used, so a plain Visual Studio
  C++ toolchain is enough. Changes the crypto library behind SFTP/SSH log reading: **not re-tested against a real SFTP/SSH server.**
- **Windows build fix (found by the GitHub Windows check):** the video code's wait for the Linux-only Xvfb socket, and some Linux-only
  tests, were not fenced off with `cfg(unix)`, so the Windows build and its tests did not compile (`cannot find unix in os`). They are
  fenced now. The same Windows run showed 8 tests that assumed Linux (systemd, X lock files, `kill`, case-sensitive paths, several
  videos at once); they now only run on Linux or check the Windows behaviour. Still not run on a real Windows machine.
- Tests: 194 pass on Linux.

## 3.6.0 — 2026-11-07
- **Admin commands from Discord (rcon): `/rcon cyclemap | slap | kick | bigtext | ban`.** Exactly these five, for members of **one
  Discord role** you choose, and **off by default**. It is only available when a server has its **rcon password entered** and the
  per-server switch ticked (*Servers → edit → More options*; greyed out until the password is there) **and** a role is chosen
  (*Settings → Rcon commands from Discord*, with a *Load roles from Discord* picker). The `/rcon` command is added to Discord when
  that is true and removed when it stops being true, without a restart. A ban requires a reason.
- **Safeguards.** Only the chosen role (Manage Server is not enough; the guild's `@everyone` role is refused even if chosen; not
  in direct messages). A player is typed as a name or number but the bot resolves it against the server's own `status` list and
  sends **only the client number**; names that fit several players are refused. Reasons and messages are cut to 80 characters and
  lose `; " \ % $ ^ ~` and non-printable text, so they cannot close the quotes or add a command. Answers are private to the person
  who ran the command; the bot's log records who ran what (never the player's address or the password); one command per person
  every 2 seconds.
- **A ban is by address** (that is how Urban Terror bans: `addip`), followed by a kick that shows the reason. It is refused for a
  bot, a player with no address, the server's own address, and an address shared by several players (kick instead). The answer
  tells you the `removeip <address>` line that undoes it.
- Reads the server's reply in **all** its packets (a full `status` is longer than one UDP packet), which the old single-packet read
  would have cut.
- Config: `servers.<key>.rcon_commands` (default off) and `discord.rcon_roles` (role ids). The configuration check names a switch
  without a password, a password without a role, and a role id that is not a number. The rcon password stays hidden in the panel.
- Tests: 193 pass (new: the `status` parser, player lookup, hostile text, every command's exact text, every ban refusal, the role
  check, when `/rcon` exists, the command's shape, a stand-in game server over real UDP, the panel's switch/role/password). The three
  key safeguards were broken on purpose and each failed a test. **Not tested:** the `/rcon` command on a real Discord server (roles,
  autocomplete, private answers), a real Urban Terror server executing `slap`, `kick`, `addip`, `bigtext` (the command words follow
  the source of a client written for UrT 4.3.4), anything on Windows.
## 3.5.1 — 2026-11-06
- **Fix: "Disallowed gateway intents were provided" (the bot stayed offline).** When any server has *Relay Discord chat into the
  game* on (with an rcon password), the bot asks Discord for the privileged *Message Content Intent*; if that switch is off in the
  Developer Portal, Discord refused the whole connection. Now the bot connects again **without** the relay by itself, so the
  scoreboards, feeds, summaries and slash commands work, and the panel (Dashboard and Setup tabs, and the Discord pill in the
  header) says in plain words what to switch on and that the relay is off. The reason a connection failed is now shown in the
  panel too (it was only in the log).
- **Browse for the map pictures.** *Servers → edit → More options → Map pictures folder* has a **Browse…** button: it lists the
  folders of the machine the bot runs on, starts in the server's `q3ut4` folder when the video is set up, and says whether the
  folder you are in holds `.pk3` archives, picture files or a `levelshots` folder.
- **Added after the first 3.5.1 build (no change to the program):** `GITHUB-GUIDE.md`, a walkthrough for publishing the project on
  GitHub (Linux and Windows commands, a fresh-history route, secret checks, the first release); and the release workflow now asks for
  write permission (`permissions: contents: write`), because a repository under a personal account gives workflows a read-only token
  and the step that attaches the installers to a Release would have failed with 403. The CI workflow is explicitly read-only.
- Tests: 180 pass (new: recognising and explaining the refused intent). **Not tested:** a real Discord connection with the intent
  switched off (the log line and Discord's behaviour come from your log; the fallback itself needs a live token), the new
  Browse… button on a real machine with Urban Terror installed, anything on Windows.

## 3.5.0 — 2026-11-05
- **The scoreboard shows the level picture of the map being played.** It changes with every map, sits under the team tables
  and is cut to **one fixed square — 320 × 320 pixels by default, whatever size the original has** — so every broadcast takes the
  same room and a channel with several broadcasts stays tidy. `crop` (default) fills the square; `pad` keeps the whole picture
  with dark bars. A map with no picture shows none; the logo is unchanged.
- **Where the pictures come from:** a folder on the machine the bot runs on — loose `<map>.jpg` files (also `.jpeg`, `.png`,
  `.tga`) or the maps' `.pk3` archives. By default the game folder of the server's video client; per server,
  `servers.<key>.levelshot_dir` (*Servers → edit → More options → Map pictures folder*) overrides it. Pictures are decoded
  with hard limits (4096 px, 8 MB), re-encoded as JPEG and cached in `data/levelshots/`; the first sight of a map prepares it in
  the background, so the picture appears a few seconds after the map starts.
- **Settings:** new `levelshots` section (`enabled`, `size` 128–640, `fit` crop|pad), on the *Branding* tab as *Map pictures*,
  with a **Find the picture** test (server + map name → the picture at its final size, the folders searched, the address Discord
  will use). Applies without a restart.
- **Needs `web.public_url`:** Discord downloads the picture from `<public_url>/levelshot/<file>`. Only the files the bot made are
  served, never the game folder. The configuration check names a missing public address (only when pictures could be found), a
  size outside 128–640 and an unknown `fit`.
- New libraries: `image` (JPEG/PNG/TGA decoding, resizing) and `zip` (reading `.pk3`), both permissive licences; the third-party
  notices list them and their dependencies.
- Tests: 179 pass (new: names, exact square output for many sizes and both fits, hostile files refused, loose files and
  archives in any letter case, cache and retry, the scoreboard picture at one fixed size, public serving, the panel test box,
  the config checks). The layout of four broadcasts in one channel was drawn from the bot's real output into a Discord-style
  page with **placeholder pictures**. **Not tested:** live Discord (how the picture really looks and whether Discord scales it
  down), real Urban Terror `.pk3` files (only synthetic archives), anything on Windows.

## 3.4.0 — 2026-11-02
- **Broadcast several game servers at the same time.** More than one server can be broadcast at once without stopping any
  other. A single channel can now carry several servers (it used to refuse a second `/gtv start` until the first was
  stopped): each gets its own scoreboard, feed, summary and Watch button, and the feed/summary titles name the server. A
  server can still be shown in several channels (its video is shared).
- **A web port for each server.** New `servers.<key>.spectator.web_port` (panel: *Player port for this server*): the server's
  video is served on a port of its own, opened when its video starts and closed when it stops, and showing only that server's
  stream (the page, status and files of other servers are refused there). The Watch link points at it by itself;
  `spectator.public_url` overrides the address (reverse proxy). `0` (default) = the shared player, so existing configs are
  unchanged. A taken port stops the video before anything is started and the message names it.
- **Discord:** `/gtv stop`, `delay`, `stream` and `cam` take an optional `server` (autocompletes to what runs in the channel;
  not needed while only one is running; asked for when it would be a guess). `/gtv stop all:True` stops every broadcast in the
  channel. New `/gtv list` shows every broadcast in every channel with its video link and viewers. The player-card menu knows
  which server it belongs to (menus posted by older versions keep working while only one server runs in the channel). Chat relay
  goes to every server in the channel that relays.
- **Admin panel:** the Dashboard lists every running broadcast with its player port and a Stop button per server; the Servers
  table has a *Player port* column; the server editor has the two new fields.
- **Configuration check** names: a player port used twice or equal to the web/admin port, a port without a web section, two servers
  publishing to the same `publish_to`/`rtmp_url`, two videos with sound on the same `pulse_source` — and, on Windows, that several
  videos cannot run at the same time (one desktop). Windows: several simultaneous videos are **not supported**; Linux only.
- Tests: 164 pass, including real TCP sockets for the per-server ports and the full start/stop path with two videos using
  stand-in client/ffmpeg programs; the panel fields were saved through headless Chromium. **Not tested:** live Discord, two real
  UrT clients and real ffmpeg streaming together (CPU load, the clients' local game ports), real PulseAudio sinks, anything on Windows.

## 3.3.1 — 2026-11-02
- **The installer offers to install the spectator-video tools.** On Linux: Xvfb (the virtual screen that makes the game client
  run headless, with no monitor), xdotool, ffmpeg and the client's libraries (software OpenGL, SDL 1.2, OpenAL) through
  apt-get, dnf, yum, pacman or zypper; `sudo` asks for the password itself, `--yes` installs only when running as root or with
  password-less sudo, and a failure never fails the install (the commands are printed instead). On Windows nothing but ffmpeg is
  needed (the client runs on the desktop, captured by gdigrab; no Xvfb/xdotool): offered through `winget` (Gyan.FFmpeg) in the
  "when I log on" mode. New: `forge-gtv install-video-deps` (any time), `install --no-video-deps`. Fedora/RHEL and openSUSE
  cannot get an H.264-capable ffmpeg from their stock repositories, so the installer says to enable RPM Fusion / Packman.
- **Installer no longer prints the browser's own warnings** (snap Firefox's `IBUS-WARNING`, AppArmor and dconf lines appeared in
  the terminal after the panel was opened); both install guides now explain that such lines are harmless.
- Tests: 148 pass. Verified for real on Ubuntu 24.04 (apt): the packages resolve and install, a second run changes nothing.
  Fedora/Arch/openSUSE package names and the Windows `winget` step were **not** run.

## 3.3.0 — 2026-11-02
- **A new Discord post for every map.** When the map changes, the old scoreboard is closed (title "🏁 FINISHED", its last
  standings, buttons removed) and the old live feed is kept under a "finished" title; a new scoreboard, feed and **Watch**
  button are posted at the bottom of the channel, so the live post is always the newest. The "Match finished" summary stays.
  Options: `discord.new_post_each_map` (default **on**; off = one post per broadcast as before) and `discord.delete_old_posts`
  (delete the previous map's posts instead; needs Manage Messages). If the new post cannot be made, the old ones keep working.
  A map change right after the bot starts reuses the first posts.
- **Viewer count.** The web player reports in with a random per-tab id every 2.5 s (`/status/<key>?v=…&p=…`); the bot keeps
  them in memory for 12 s (no addresses, nothing on disk). Shown as "👁 N watching the stream" on the scoreboard and the
  video page, on the panel's Dashboard (playing / waiting), and as "Peak viewers" in the match summary and archive JSON.
- **Clan branding.** New `branding` settings and panel tab: clan name, logo, icon, accent colour, with a live preview.
  Name + icon appear above each post's title, the logo in its corner, the colour on the feed/summaries/player cards (the live
  scoreboard keeps red/blue for the leading team); the video page gets the name, logo and tab icon. Pictures (PNG, JPEG,
  GIF, WebP, 2 MB, type checked by content, SVG refused) are uploaded in the panel, stored in `data/brand/` under a content
  hash and served publicly at `/brand/<name>` so Discord can fetch them (needs a reachable `web.public_url`), or you paste an
  https address. Changes apply live, no restart. **The credit footer "The Forge GTV v… · owner [TFG]Aciddrop" is added to every
  post and the video page by code and no setting changes or removes it** (covered by tests).
- **Admin panel: this computer only, or remote.** Default is unchanged (127.0.0.1). *Settings → Who can open this panel* (and
  `forge-gtv admin-access show|local|remote [--allow ADDR]… [--password P]`) switches it to listen on all addresses. Safeguards:
  the password is asked again and a **new 12+ character password** is required; optional `admin.allowed_ips` (addresses and
  CIDR ranges, this computer always allowed, a list that would lock you out is refused); every request is checked against the
  current settings, so switching back to local cuts other computers off at once; while remote, passwords must be 12+
  characters; the generic settings save / Python import cannot change `admin.host` or `admin.allowed_ips`; the session cookie
  is `Secure` behind an HTTPS proxy (`X-Forwarded-Proto`); a warning is logged at start-up. Plain HTTP: use a VPN, SSH tunnel
  or HTTPS proxy.
- Docs: README (new sections), both install guides and the ports diagram updated (no more "never open 8787" — now "never
  forward 8787 on your router"). New tests: 27 (111 → 138 pass).
- Upgrading: nothing to do; old configs load unchanged. Note the default is now one post per map; set
  `discord.new_post_each_map` to `false` to keep the old behaviour.

## 3.2.0 — 2026-11-02
- **Renamed: the project is now "The Forge GTV"** (it was "UrT GTV for Discord"). The program, service, folder and files are
  `forge-gtv` (installer `forge-gtv-setup-<version>-<os>`, Windows task "The Forge GTV", panel, installer, web player, Discord
  footers and all documentation report the new name). The `/gtv` Discord command is unchanged. The config file format did not
  change: to move from an old install, uninstall the old one (`urt-gtv uninstall`, keep settings), install this, and copy
  `shared/config.json` across. `URT_GTV_CONFIG` / `URT_GTV_SERVICE` are still read; new installs write `FORGE_GTV_*`.
  Earlier entries below keep the old name on purpose.
- **Open source:** released under the **GNU General Public License v3.0 or later** (`LICENSE`, SPDX headers in every source file,
  `THIRD-PARTY-NOTICES.md`, `Cargo.toml` license). New `forge-gtv license [--full]` prints the notice / full text; the installer, the
  admin panel (login page and a Settings → *About* card), the web player pages and `forge-gtv version` show the licence and
  no-warranty notice. Disclaimers added: no warranty, not affiliated with Frozen Sand / Urban Terror / Discord Inc., Urban Terror
  not included, players' information, Windows untested.
- **GitHub-ready:** `CONTRIBUTING.md`, `SECURITY.md`, issue and pull-request templates, a CI workflow (Linux; Windows as an
  informational job), `.gitattributes`, `.gitignore` (`dist/` is no longer tracked), release workflow uploads the licence files.

## 3.1.9 — 2026-11-02
- **Game chat is no longer broadcast.** (1) Player chat lines in `games.log` (`say`, `sayteam`, `tell`) no longer become
  entries in the Discord live feed. (2) The hidden spectator client now hides chat on screen (new setting
  `spectator.hide_chat`, default on; panel checkbox *Hide the in-game chat on the video*): its boot config sets
  `cg_chatHeight 0`, `cg_teamChatHeight 0`, `cg_chatTime 0`, `cg_teamChatTime 0` and `con_notifytime 0`, so neither public
  nor team chat nor console notices appear in the video. The opt-in Discord→game relay (`relay_chat`, off by default) is
  unchanged, but what it says in the game is not shown in the video either.

## 3.1.8 — 2026-11-02
- **Documentation:** `INSTALL-LINUX.md` and `INSTALL-WINDOWS.md` rewritten as picture walkthroughs (`docs/img/`): a 7-step
  roadmap, an account chooser (user vs `sudo` / administrator), real installer and panel screenshots, a port map and a video
  pipeline diagram. `tools/guides_html.py` builds single-file HTML copies with the images embedded. The two Windows
  Command Prompt pictures are labelled illustrations (the Windows build is still untested).
- **Escape is now sent 60 seconds after joining and after each map load** (new setting `spectator.escape_delay`, default
  60; panel field *Send Escape after (seconds)*). The other spectate keys (`4`) still go right after the game has settled.
  Escape is pressed once per join / map load, only while the client is still on the server, and a newer map load restarts
  the minute. `escape_delay: 0` keeps the 3.1.7 behaviour (Escape first, with the other keys).

## 3.1.7 — 2026-11-02
- **The bot now presses Escape to clear the join-team menu**, then `4` (spectate): `spectator.spectate_key` is a list of
  keys pressed in order, one second apart, once the client has joined and after every map load; the default is
  `Escape 4`. Retries (when the game log still shows a team) press only the non-Escape keys, because Escape toggles the
  in-game menu. For a server that shows no team menu set the keys to just `4`. Windows sends `{ESC}`. The panel field
  *Spectate keys* explains this; settings saved by 3.1.6 keep their `4` until you change them.

## 3.1.6 — 2026-11-02
- **The bot presses `4` in the game once it has joined the server and after every map load**, so the client picks
  "spectate" in the team menu. Map loads are detected from the game log (`InitGame`) and from a change of map in the status;
  the two reports of one load are merged. If the game log shows the client still on a team the key is pressed again every
  5 s (max 5 times per moment). New setting `spectator.spectate_key` (default `4`, any key name such as `F5` or
  `KP_4`, empty = off); panel field *Spectate key*. It works together with `team s` from 3.1.5.

## 3.1.5 — 2026-11-02
- **The spectator client now stays a spectator and never picks a team.** Once it is on the server the bot sends `team s`
  to it; if the game log shows it on red/blue/free (e.g. the server auto-joins players with `g_teamAutoJoin 1`) it is
  moved back every few seconds until the server agrees. Without a `games.log` the command is sent once per client
  start. Setting `spectator.force_spectator` (panel: *Always stay a spectator*), on by default.

## 3.1.4 — 2026-11-01
- **Fix: the web player page opened but never showed the video.** The access cookie was set without `Path=/`, so
  browsers sent it only to `/watch/...` and never to the video files (`/hls/...`), which answered 403. The cookie now
  covers the whole site. (Found by driving a real browser against the real Xvfb -> ffmpeg -> web pipeline.)
- The player now says what is happening instead of a black box: "video source is starting", "building the Ns
  anti-ghosting delay - about N seconds left", "source stopped updating", "access key missing - open the Watch link
  again" (new `/status/<key>`, key required). It keeps retrying while the delay builds up and shows the player's own
  error detail under the video for support.
- The player library (hls.js 1.5.17, Apache-2.0, `assets/hls.js-LICENSE.txt`) is now served by the bot itself instead of
  cdn.jsdelivr.net, so viewers on networks that block public CDNs get a working player.

## 3.1.3 — 2026-11-01
- **Browse… buttons** for the games.log path (this machine or over SFTP), the UrT client program and the UrT folder:
  click through folders instead of typing paths. Programs-only / `.log`-only filters, a name filter, drive list on
  Windows, and a "did you mean …?" button when a typed folder is misspelled (`GamesServer` → `GameServer`). Choosing the
  client program fills in the UrT folder. The picker lists names only (new `POST /api/browse`, login required).
- Mistyped paths now explain themselves: the log tail warning, `check-servers` and the video check add
  "Did you mean …?" when a close existing path is found.
- Fix: a mistyped public address such as `https//example.com/:8080` produced a broken Discord Watch button
  (Discord refused every message edit). The address is now repaired when it is used and when it is saved
  (`https//host/:8080` → `https://host:8080`), and `check-config` / the video check say what was wrong.
- A missing Xvfb / client / ffmpeg program is now named in the log with what to do about it, instead of
  "No such file or directory".

## 3.1.2 — 2026-11-01
- Fix: "the X display is not reachable" / client keeps restarting. A leftover `/tmp/.X<n>-lock` or socket owned by
  another user (typically from an earlier run with `sudo`) could not be removed by the bot's account, so Xvfb refused
  to start while the stale socket file made the bot think the display was up. The bot now skips display numbers that
  are busy or blocked, uses the next free one, and only treats the display as ready when it accepts connections.
- When the client or ffmpeg cannot reach the display, the log now also shows Xvfb's own last lines (or says Xvfb
  wrote no log / is not installed).

## 3.1.1 — 2026-11-01
- New step-by-step guides: `INSTALL-LINUX.md` and `INSTALL-WINDOWS.md` (user vs `sudo` / administrator, services, video,
  firewall, upgrade/rollback/uninstall, troubleshooting).
- Saving the configuration keeps the file's owner, so a `sudo urt-gtv reset-admin-password` can no longer leave a
  root-owned `config.json` the service user cannot read.
- Windows: `shared\` is restricted with `icacls` (SYSTEM, administrators, installing user); the logon task is created
  with `/IT`; the installer defaults to "when I log on" for non-administrators and explains a start-up task needs an
  administrator. (Windows paths remain untested.)

## 3.1.0 — 2026-11-01
- **Video on the CPU or the GPU.** New per-server `encoder` setting: `cpu` (default), `auto` (best GPU that passes
  a test, else CPU), or `nvenc` / `vaapi` / `qsv` / `amf`. Pick it under *Servers → Spectator video → Video
  processing*.
- **GPU detection that proves it works.** *Detect GPU & test encoders* (panel), `urt-gtv check-gpu` (command line)
  and the Video check look for hardware, then run a short real test encode with the CPU and every GPU encoder
  in your ffmpeg, report speed, explain failures in words (driver missing, no permission on /dev/dri, ...) and
  recommend one that actually produced video. `auto` runs it once at stream start and remembers the result.
- Only the encoding moves to the GPU; the game client still renders in software inside Xvfb (the report says so).

## 3.0.4 — 2026-11-01
- Video check log view: blank lines are dropped, repeated lines are folded ("(x2)"), and the harmless Xvfb
  `libEGL warning ... /dev/dri/card0: Permission denied` is labelled as harmless.

## 3.0.3 — 2026-11-01
- Web player: opening the bare address (e.g. `http://host:8080/`) used to give a bare 404. It now goes straight to the
  running stream (or lists several), says "No live broadcast" with what to do when none is running, and asks for
  the Discord link when the player is private. Other unknown pages and `/watch/<key>` with no stream show a readable
  page instead of an error line. (Video is only served while a broadcast was started with `stream:True`.)

## 3.0.2 — 2026-11-01
- Fix a false alarm in the Video check: Xvfb's harmless `libEGL warning: failed to open /dev/dri/card0:
  Permission denied` (no GPU on a headless box; it falls back to software rendering) was reported as
  "stream/ not writable". GPU/Mesa probing noise is now ignored; real permission errors are still reported,
  with the offending line quoted.

## 3.0.1 — 2026-11-01
- **Clean uninstall:** `urt-gtv uninstall` now asks "keep my settings" or "clean uninstall"; `--clean` removes the
  service, program, settings, data, logs and the install folder (typed confirmation; `--yes` for scripts;
  `--backups` also deletes `.bak-*` folders). Shows exactly what it will delete first, stops a bot that was
  started by hand, and refuses to touch any folder that is not an UrT GTV install.
- Add Server: the log file can be any path (local or over SSH). Pick a saved SSH login or create one right in
  the form, then **Test SSH login + log file**: it separates "cannot log in" from "logged in but the file is
  missing", and offers the host-key approval step inline.
- Fix: a system service installed with sudo could not write its own `shared/` files (config, logs, stream/),
  causing "permission denied" / "not writable". The installer now hands `shared/` to the service user.
- Video check: new **write access** test that really tries to write in the stream folder and names the folder,
  its owner and the exact `chown` command; the hint now quotes the log line that triggered it.

## 3.0.0 — 2026-11-01 (Rust edition)
- Complete rewrite in Rust: one self-contained program, no Python or pip needed.
- New admin panel (localhost, password-protected): Discord setup wizard, any number of game servers,
  SFTP connections with host-key approval, per-server tests, video pipeline check, logs, import from the
  Python config, restart.
- Self-installer: `urt-gtv install` (Linux systemd system/user service; Windows Task Scheduler),
  versioned `releases/`, upgrade keeps config and data, clean reinstall with backup, rollback, uninstall.
- Video check warns when `web.public_url` is a private/LAN address.
- Windows: installer, service registration and `gdigrab` video are written but untested.
- Python edition (v2.2.x) is unchanged and still supported.
