# The Forge GTV — Windows install guide

**Owner: [TFG]Aciddrop** · Version 3.9.7 · Windows 10 / 11 (64-bit), also Windows Server 2019 and newer

> ## ⚠ Read this first: the Windows build is untested
> The program was written and tested on **Linux**. The Windows installer, the Task Scheduler registration, the keep-alive
> loop and the spectator video were written but have **never been compiled or run on a real Windows machine** by the author
> (GitHub's build service compiles and tests the Windows file, but nobody has run it on Windows). The scoreboard, kill feed,
> admin panel and everything else that is not Windows-specific is the same code that was tested on Linux.
> Expect that something small may need a fix on first use; if so, copy the error text (or the output of
> `forge-gtv check-config`) and report it. Steps that are least certain are marked **(untested)**.
>
> **About the pictures.** The *admin-panel* pictures are real screenshots of the same web page that Windows serves (taken
> on Linux, because it is identical; the folder names in them are Linux paths). The two *Command Prompt* pictures are
> **illustrations** built from the installer's own text and marked "ILLUSTRATION" — they are **not** screenshots from a
> Windows machine. Diagrams are drawings. The **red numbered circles** were added to point at things; the text calls them
> ①, ②, ③ … Windows' own dialogs (SmartScreen, UAC) are described in words, not imitated.

> Looking for Linux? See `INSTALL-LINUX.md`. · Free software under the GNU GPL v3 or later, no warranty — see the end of this guide.

![The whole install in 7 steps](docs/img/dia-roadmap-windows.png)

## What you need before you start

| You need | Details |
|---|---|
| **A 64-bit Windows PC** that stays switched on | Windows 10 or 11 (or Server 2019+). It must not go to sleep while the bot should run. |
| **Your Urban Terror server's address** | The IP address or name, and the UDP port (27960 unless you changed it). |
| **Access to the server's `games.log`** | For the live kill feed. Without it you still get the scoreboard. |
| **A Discord account** that may add a bot to your Discord server | You need the **Manage Server** permission there. |
| **About 15 minutes** | Longer if you also set up video (Part 8). |

You do **not** need Python, Rust or a database. For **video only**: a full `ffmpeg`, the Urban Terror client, and a Windows
session that stays logged in and unlocked (Part 8).

**Opening PowerShell:** press the **Windows key**, type `powershell`, press Enter. (Some steps below say *administrator*
PowerShell: right-click the entry instead and choose **Run as administrator**.)

## The 10-minute path

Do steps 1–7 and skip anything marked *(more)*.

| Step | Do this | Administrator? |
|---|---|---|
| 1 | Pick how to install (Part 1) | – |
| 2 | Download and check the installer (Part 2) | no |
| 3 | Run it (Part 3) | only for the "at start-up" choice |
| 4 | Open the panel and sign in (Part 4) | no |
| 5 | Connect Discord (Part 5) | no |
| 6 | Add your game server and kill feed (Part 6) | no |
| 7 | Prepare `server.cfg`, then in Discord type `/gtv start` (Part 7) | – |

---

## 1. Choose how to install (the only real decision)

![Which install should I pick?](docs/img/dia-account-windows.png)

* **A — "When I log on" (recommended):** double-click the installer as a normal user. Runs as **you**. Needed for video.
* **B — "At computer start-up":** right-click → **Run as administrator**. Runs as the **SYSTEM** account at boot, before anyone
  logs on. **No video** (SYSTEM has no desktop).
* **C — "Don't register anything":** you start the bot yourself.

Key points:

* Windows shows the **UAC** question ("Do you want to allow this app to make changes?") only when you choose *Run as
  administrator*. A normal double-click never needs it.
* A start-up task can only be created by an administrator. Without admin rights the installer stops with *"could not
  create the scheduled task"*; nothing is lost — re-run it as administrator, or pick A.
* The installer makes the settings folder (`shared\`, which holds your Discord token and password hash) readable only by
  **you, administrators and SYSTEM** **(untested)**.
* One install = one owner. Do not install once as administrator and later upgrade as a normal user into the same folder.

## 2. Download and check the installer

**① Get two files from the Releases page.** In a browser open <https://github.com/Aciddrop75/Forge-GTV/releases>, open the newest
release (top of the list), scroll to **Assets** and download the two **Windows** files:

![Which files to download](docs/img/dia-release-download.png)

* `forge-gtv-setup-3.9.7-windows-x86_64.exe` — the installer (the number is the version you downloaded).
* `SHA256SUMS-windows-x86_64.txt` — its checksum, to prove the download is complete and untampered.

Put both in your **Downloads** folder — **not** in the folder you will install to (the installer refuses that).

**② Check it** (recommended). In PowerShell:

```powershell
cd "$env:USERPROFILE\Downloads"
$h = (Get-FileHash .\forge-gtv-setup-3.9.7-windows-x86_64.exe -Algorithm SHA256).Hash
if ((Get-Content .\SHA256SUMS-windows-x86_64.txt) -match $h) { "OK - the file is intact" } else { "DOES NOT MATCH - download it again" }
```

If it says **DOES NOT MATCH**, delete both files and download again — do not run it.

**③ SmartScreen ("Windows protected your PC").** The file is not code-signed, so Windows may warn the first time. If the check
above said OK, click **More info → Run anyway**. If the browser marks the download as blocked: right-click the file →
**Properties** → tick **Unblock** → OK.

**④ Antivirus** tools sometimes flag new unsigned programs. If yours quarantines the file, add an exception — or build it
yourself (Part 12).

## 3. Run the installer

### Option A — normal user, starts when you log on

Double-click the installer (or run it from PowerShell). A console window opens. **This picture is an illustration, not a
screenshot** — the wording is the installer's own, taken from its source:

![Installer on Windows, Option A (illustration)](docs/img/term-win-installer.png)

1. **①** The installer you started.
2. **② Install directory** — press Enter (`%LOCALAPPDATA%\forge-gtv`, for example `C:\Users\you\AppData\Local\forge-gtv`).
3. **③ How should the bot start?** — press Enter for **2) When I log on** (the default when you are not an administrator).
4. **④ Admin panel port** — press Enter for `8787`. Change it only if another program already uses 8787.
5. The summary under **This will:** lists what it is about to do. Near the end it may ask **Install ffmpeg?** — see the next box.
6. **⑤ The panel address**, `http://127.0.0.1:8787/`.
7. **⑥ The password — write it down now; it is shown only once.** You can change it later in the panel (Settings). The window
   waits for Enter before it closes. If the browser does not open by itself, open **http://127.0.0.1:8787/**.

> **Install ffmpeg? (untested on Windows.)** This question appears only for the *When I log on* mode, and only if `ffmpeg` is not
> found. ffmpeg is needed for **spectator video only** — the scoreboard and kill feed work without it. If `winget` exists the
> installer offers `winget install --id Gyan.FFmpeg -e`. **Windows needs no Xvfb or xdotool** (those are Linux tools: on Windows
> the game runs on your desktop and ffmpeg captures it). New programs reach the `PATH` of *new* sessions only, so restart the bot
> (or log off and on) afterwards. Without `winget` the installer says where to download a full build. Skip it with
> `--no-video-deps`; do it later with `forge-gtv install-video-deps`.

What happens **(untested)**: it copies itself to `…\forge-gtv\releases\<version>\forge-gtv.exe`, creates the launcher
`forge-gtv.cmd`, writes `shared\config.json` with a generated password, restricts `shared\` with `icacls`, registers a Task
Scheduler task **The Forge GTV** that runs `forge-gtv.exe supervise` at your logon (only while you are logged on), and starts it.

**"Access is denied" when it registers the task** (some policies allow logon tasks only for administrators): re-run the
installer **as administrator** and choose option 2 again — the task still runs as *you*. Fallback: option 3 plus a Startup shortcut (below).

### Option B — administrator, starts with the computer *(more)*

1. Right-click the installer → **Run as administrator** → **Yes** on the UAC prompt (or run it in an *administrator* PowerShell).
2. The defaults are now `C:\ProgramData\forge-gtv` and **1) At computer start-up**. Press Enter at each question:

![Installer run as administrator (illustration)](docs/img/term-win-admin.png)

3. It creates the task **The Forge GTV** running `forge-gtv.exe supervise` at boot as **SYSTEM** with highest privileges, then starts it **(untested)**.

Notes for B: SYSTEM has no desktop → **spectator video cannot work**; scoreboard, kill feed, summaries and the panel work
normally. `C:\ProgramData` is shared by all users, so `shared\` is locked down to administrators, SYSTEM and the installing
account. Anything that controls the task (`forge-gtv start/stop/restart/uninstall`) needs an **administrator** window.

### Option C — no automatic start *(more)*

Choose **3) Don't register anything**. **The bot is then not running yet** — start it yourself when you want it, and leave the
window open while you use it (the panel and Discord only work while it runs; **Ctrl+C** stops it cleanly):

```bat
"%LOCALAPPDATA%\forge-gtv\forge-gtv.cmd" run
```

**Start it automatically without Task Scheduler (no administrator needed):** press **Win + R**, type `shell:startup`, Enter;
create a shortcut there with the target `"%LOCALAPPDATA%\forge-gtv\forge-gtv.cmd" supervise` and set *Run* to **Minimized**
(`supervise` keeps the bot alive and lets the panel's Restart button work).

### Unattended install *(more)*

```powershell
# type the password without showing it (works in Windows PowerShell and PowerShell 7):
$env:FORGE_GTV_PASSWORD = [System.Net.NetworkCredential]::new('', (Read-Host -AsSecureString 'Admin password')).Password
.\forge-gtv-setup-3.9.7-windows-x86_64.exe install --yes --service logon --no-open
# administrator PowerShell:
.\forge-gtv-setup-3.9.7-windows-x86_64.exe install --yes --service startup --dir "C:\ProgramData\forge-gtv" --no-open
.\forge-gtv-setup-3.9.7-windows-x86_64.exe install --dry-run --yes --service logon     # show what would happen, change nothing
```

Options: `--dir`, `--service startup|logon|none`, `--admin-port N`, `--password P`, `--existing upgrade|clean|fresh`, `--no-video-deps`,
`--no-open`, `--dry-run`, `--yes`. Prefer the `FORGE_GTV_PASSWORD` environment variable to `--password`: a password typed after
`--password` stays in your command history. Without either, a random password is generated and printed once.

## 4. Open the admin panel and sign in

Open **http://127.0.0.1:8787/** in a browser **on this PC** (type exactly that, or `http://localhost:8787/`).

![Sign-in page (real screenshot)](docs/img/panel-login.png)

**① type the password, ② Sign in.** You land on the Dashboard. The yellow label **"Discord: no token"** at the top is normal for
now. The *Getting started* list ticks itself off as you go:

![Dashboard (real screenshot)](docs/img/panel-dashboard.png)

**Panel will not open?** With option C the bot has to be started first (Part 3). Otherwise run `forge-gtv status` and `forge-gtv logs`.

By default the panel answers on this PC only (`127.0.0.1`), which is the safest setting. It also **refuses a request that
arrives under another name**: open it as `127.0.0.1` or `localhost` — typing the PC's name or address, or putting a reverse proxy
in front, gives *"Open the admin panel as http://127.0.0.1:PORT …"* (a protection against websites that try to talk to the
panel behind your back). To reach it from another computer use **Remote Desktop**, or an SSH tunnel
(`ssh -L 8787:127.0.0.1:8787 you@this-pc`, which needs the *OpenSSH Server* Windows feature).

![Settings → Who can open this panel (Linux screenshot; the Windows panel is the same page)](docs/img/panel-access.png)

**Or switch on *remote access*** (untested on Windows like everything else here): panel → **Settings → Who can open this
panel → Let other computers open the panel…**. You type your password again and choose a **new password of 12+ characters**;
list your own address(es) so nobody else can try. Then restart (`forge-gtv restart`) and allow `forge-gtv.exe` on
**Private networks** in the firewall prompt. The panel uses plain HTTP: use it over a VPN or on your home network only, never
forward port 8787 on your router. To undo it: **Back to this computer only**, or `forge-gtv admin-access local`.

**Windows Firewall prompt.** The first time the program listens, Windows may ask whether to allow `forge-gtv.exe`. For the
panel it does not matter while it is local only: allow **Private networks only**. The video player (8080) does need to be allowed
(Part 8).

## 5. Connect the bot to Discord

![Connecting the bot to Discord](docs/img/dia-discord.png)

**In the Discord Developer Portal** (a web page; sign in with your Discord account):

1. Open <https://discord.com/developers/applications> → **New Application** → give it a name (this becomes the bot's
   name) → **Create**.
2. In the left menu click **Bot**. Under **Token** press **Reset Token** (Discord may ask for your password or 2-factor
   code), then **Copy**. **The token is a password for your bot — never post it anywhere.** It is shown only once; if you
   lose it, press Reset Token again.
3. Scroll to **Privileged Gateway Intents**. Leave **all of them off**. The only one you may ever want is **Message
   Content Intent**, and only for the optional Discord→game chat relay.

**In the admin panel**, open the **Setup** tab:

![Setup tab (real screenshot)](docs/img/panel-setup.png)

4. **① Paste the token** into *Bot token*, then press **② Check token**. A green line appears: *"✔ Token belongs to
   [your bot's name] — Invite it to your Discord server"*. A red ✘ line means the token was copied wrongly (try again, with no
   spaces) or has been reset (copy the new one).
5. Press **③ Save & connect**. The yellow "Discord: no token" label at the top changes to the bot's connected state, and
   the Dashboard ticks *Add your Discord bot token* and *Connect the bot to Discord*.
6. Click the **"Invite it to your Discord server"** link from step 4 (it shows after *Check token*), choose your Discord
   server, and **Authorize**. This adds the bot and its slash commands. The link asks for exactly these permissions: Send
   Messages, Embed Links, Read Message History and Add Reactions.
7. **Private channel?** The bot can only post where it may see the channel. In Discord open the channel's settings →
   **Permissions**, add the bot (or its role, named like the bot) and allow **View Channel, Send Messages, Embed Links and Read
   Message History**.

The `/gtv` commands need the **Manage Server** permission by default. To allow only certain people, use **Settings → Discord
access** (comma-separated Discord user IDs; with Developer Mode on, right-click a person → *Copy User ID*).
**④ Add a server** on the same Setup tab takes you to Part 6.

## 6. Add your game server and the live kill feed

**Servers → + Add server** (or **④ Add a server** on Setup).

![Add a game server (real screenshot)](docs/img/panel-add-server.png)

* **① Key** — a short name, for example `main`. You pick the server by this name in Discord.
* **② Host** — the game server's IP address or name. The **Game port (UDP)** next to it is 27960 unless you changed it.
* **③ Where is games.log?** (the file that gives the live kill feed)
  * *None* — scoreboard only, no kill feed.
  * *On this machine (a file path)* — the game server runs on this PC. Use **④ Browse…**.
  * *On another machine (over SFTP)* — pick a saved SSH login or **+ New SSH connection…**, then **Browse…** on that machine.
* Press **Test connection**. It shows **UDP status** (must be `ok`: the game server answered) and **games.log** (whether the
  file was found and can be read). Fix any **PROBLEM** (each has a hint), then **Save**.

### Use Browse… instead of typing

On Windows the picker lists your **drives first**, then folders. **①** shows the folder you are in (**Up** and **Home** move around,
or type a folder and press **Go**). **②** Click through the folders to the file, for example `C:\UrT\q3ut4\games.log`
(double-clicking a file chooses it). **③ Choose this file** fills the path in. (This picture is the same picker on Linux.)

![File picker (real screenshot, Linux paths)](docs/img/panel-browse.png)

If you type a path and it is rejected, use forward slashes or doubled backslashes. For SFTP the first connection shows the host's
fingerprint for you to approve.

## 7. Prepare the Urban Terror server, then start the broadcast

In the game server's `server.cfg`:

```
set g_log "games.log"
set g_logsync "2"        // 2 = continuous: every line is written at once, so the kill feed is live
set g_loghits "1"        // needed for headshot markers
```

Then **restart the game server** so it reads them. (`g_logsync "2"` is the value documented for Urban Terror 4.1 and 4.2. If your
kill feed still arrives late or in bursts, the game is buffering the log — try `1`.) If the game server runs on **this** Windows
PC, the bot's account must be able to **read** `games.log` (Option A: it is your own account; Option B: SYSTEM can read almost
everything). On another machine use SFTP with a key file or password.

**Now in Discord**, in the channel where the scoreboard should appear, type **`/gtv start`**, pick your server, and send. (Typing
`/gtv` shows the command list. Optional: `delay:` is the anti-ghosting delay in seconds, `stream:True` adds video — Part 8.)
**What you should see within a few seconds:** the bot posts a scoreboard message with the map and the players, which updates by
itself, and — if you gave it a `games.log` — a live feed message with kills and events. `/gtv stop` ends it, `/gtv list` shows
everything that is running. You can also start a broadcast from the panel: **Dashboard → Start a broadcast from here** (it needs
the channel's ID: with Developer Mode on, right-click the channel → *Copy Channel ID*).

If `/gtv` is missing or nothing is posted, see Part 13.

---

## 8. Spectator video on Windows — experimental **(untested)**

![How the spectator video works on Windows](docs/img/dia-video-windows.png)

On Windows the hidden spectator is the **real Urban Terror client running on your desktop**, captured by ffmpeg
(`gdigrab`). It joins as a spectator and never picks a team. Requirements:

1. **Choose "When I log on"** (Option A). Video does not work with the SYSTEM start-up mode.
2. **Stay logged in with the screen unlocked.** Locking the PC or logging off makes the capture black or stops it
   (disconnecting a Remote Desktop session also ends the desktop — use the console or a machine/VM that keeps its session).
   Keep the game window **un-minimised**. Do not use the keyboard in that window while it runs (the camera director and the
   spectate keys are sent to it with PowerShell `SendKeys`).
3. **ffmpeg:** the installer can do this (`forge-gtv install-video-deps`, uses `winget`); or install a **full** build (for example
   *gyan.dev → release full*) and add its `bin` folder to `PATH`. `ffmpeg -devices` must list `gdigrab`, and `ffmpeg -encoders` must list `libx264`.
4. **Urban Terror client + game files** in a folder you can read and run (for example `C:\UrbanTerror43\`).
5. *Servers → edit → ☑ Enable spectator video* (the form below is the real panel; paths are Linux examples):

![Spectator video settings (real screenshot)](docs/img/panel-video-form.png)

   * **① UrT client program** — **Browse…** to `C:\UrbanTerror43\Quake3-UrT.exe` (your exact file name).
   * **② UrT folder** — `C:\UrbanTerror43` (the folder that contains `q3ut4\`). Optionally set the client's **window title**
     (`window_title` in the config) so only that window is captured.
   * **③ Video processing** — *CPU* works everywhere; **Detect GPU & test encoders** also tests NVIDIA (NVENC), Intel (Quick Sync)
     and AMD (AMF) with a real encode.
   * **④ Spectate keys** default `Escape 4`: *Escape* clears the "join a team" menu, *4* is the spectate entry. On a server with
     no team menu use just `4`. **Send Escape after** is 60 seconds (once after joining and after each map load).
   * Leave **Hide the in-game chat on the video** ticked so nothing typed in the game is shown to viewers. (Game chat is also never
     posted in the Discord live feed.)
6. **Turn on the web player and set its address** — *Settings → Video web player*:

![Video web player settings (real screenshot)](docs/img/panel-settings-player.png)

   **① Run the video web player · ② Public URL** (for example `http://your-public-address:8080`) **· ③ Save.** If the panel says
   *restart needed*, use **Settings → Restart the bot**.
7. **Check it** — *Video → Run video check* names the first broken stage (real screenshot from a Linux machine, so the
   rows about Xvfb/x11grab are replaced by gdigrab on Windows):

![Video check (real screenshot, Linux)](docs/img/panel-video-check.png)

8. Start with `/gtv start … stream:True`.

### Letting viewers in — the one port that matters

![Which ports matter](docs/img/dia-network-windows.png)

Open **8080** in Windows Firewall — this needs an **administrator** PowerShell:

```powershell
New-NetFirewallRule -DisplayName "The Forge GTV player" -Direction Inbound -Protocol TCP -LocalPort 8080 -Action Allow -Profile Private
```

Use `-Profile Any` only if viewers come over the internet. People outside your network also need a **router port-forward**
for TCP 8080. A LAN address such as `http://192.168.1.20:8080` works only on your own network. Keep 8787 (the panel) closed to the
internet; it needs no router port-forward, even with remote access on.

### Several servers on Windows

Scoreboards, kill feeds and summaries work for **any number of servers at the same time**: type `/gtv start` once per server, in
different channels or in the same one (`/gtv list` shows them; add `server:<key>` to `/gtv stop`, `delay`, `stream` and `cam`
when a channel shows more than one, or `/gtv stop all:True`).

**Video for several servers at the same time is not supported on Windows.** Every game client opens on the one desktop, in the
same corner, so the pictures would cover each other. Broadcast one video at a time here (turn the video of one server off with
`/gtv stream enable:False server:<key>` before starting another's). *Settings → Configuration problems* shows a warning when
more than one server has video. Several simultaneous videos each on a port of their own — *Servers → edit → Player port for this
server* — works on **Linux**, which gives every video its own virtual screen. (You can still use a per-server port on Windows
for one video at a time; open that port in Windows Firewall like 8080. This was not run on Windows either.)

### Map pictures in the scoreboard *(not tried on Windows)*

The scoreboard shows the level picture of the map being played, cut to one square (320 × 320 by default). The bot reads it from
a folder on this PC: the game folder of your video client (`q3ut4`, with `<map>.jpg` files or the maps' `.pk3` files), or the
folder you give in *Servers → edit → More options → **Map pictures folder*** (press **Browse…** to pick it), for example
`C:\UrbanTerror43\q3ut4`. Discord fetches the picture from your web address, so **Settings → Public URL must be set** and port
8080 open in Windows Firewall. Test it in *Branding → Map pictures → Find the picture*; size (128–640) and *crop / pad* are on the
same card. The picture shows a few seconds after a map starts. The picture code is the same as on Linux and its tests passed
there; it has **not** been run on Windows.

### Game sound on the video *(not tried on Windows)*

In the server's video settings choose **Sound on the video → Game sound**, press **List sound devices** and pick the device
ffmpeg should record, then Save. To record what the PC plays, enable **Stereo Mix** first (Settings → System → Sound → More
sound settings → Recording tab → right-click → *Show Disabled Devices* → enable *Stereo Mix*), or install a virtual audio
cable and set the game's output to it. Everything that device carries ends up on the video, so mute other programs.

### Admin commands from Discord — rcon *(not tried on Windows)*

Off until you switch it on. In the panel: **Servers → edit → More options** — enter the server's **rcon password** and tick *Let the
Discord server-admin role run rcon commands* (it is greyed out until the password is there); then **Settings → Rcon commands from
Discord** — add the **people** who may use it (paste a Discord user id and press *Add this id*, or search by name) and/or press
*Load roles from Discord* and tick an admin role, then **Save**. In Discord, those people and members of that role get
`/gtv rcon cyclemap`, `slap`, `kick`, `bigtext` and `ban` (a ban needs a reason). With more than one server switched on, you pick
the server from a drop-down first. Nothing else can be sent; answers are private to the person who ran it. Everyone chosen can
kick and ban, so keep the list small. Details and safeguards: `README.md`.

## 9. Day-to-day commands

Use the launcher `forge-gtv.cmd` in your install folder (`%LOCALAPPDATA%\forge-gtv` or `C:\ProgramData\forge-gtv`). Open **Command
Prompt** (or PowerShell, then type `.\forge-gtv.cmd`) in that folder, or add the folder to `PATH`.

| Command | What it does | Administrator needed? |
|---|---|---|
| `forge-gtv status` | task status | A: no · **B: yes** |
| `forge-gtv start` / `stop` / `restart` | control the task | A: no · **B: yes** |
| `forge-gtv logs -n 100` / `logs -f` | show / follow the log | no (B: readable by administrators and SYSTEM) |
| `forge-gtv check-config` | list configuration problems in plain words | no |
| `forge-gtv check-servers` | test game-server connections (UDP + games.log) | no |
| `forge-gtv check-stream` | walk the video pipeline | no |
| `forge-gtv check-gpu` | detect GPUs and test-encode | no |
| `forge-gtv reset-admin-password` | new panel password (printed), then restart | same account as the install |
| `forge-gtv admin-access show` | who may open the panel | no |

The log is `…\forge-gtv\shared\logs\bot.log`; the task's history is in **Task Scheduler → Task Scheduler Library → The Forge GTV**.
**Forgot the password?** `forge-gtv reset-admin-password`, then `forge-gtv restart`. The new password is printed once; to choose
it yourself set `FORGE_GTV_PASSWORD` first (see the unattended install).

## 10. Upgrade, roll back, uninstall

**Is there a new version?** The panel's **Settings → Updates** looks at the GitHub Releases page (at start-up, every 6 hours
and with **Check now**) and links the new release. On Windows the update itself is still installed with the new installer, as
below; only Linux installs replace themselves.

**Upgrade.** Download the newer installer (Part 2) and run it **the same way you installed** (as administrator for B). It finds
the install and asks: **Upgrade** (keeps config, data, logs, task) · **Clean reinstall** (old folder moved to
`<folder>.bak-<timestamp>`) · **Abort**.

**Roll back** (administrator window for B; re-registers the task for the older version **(untested)**):

```bat
forge-gtv rollback            :: previous version
forge-gtv rollback 3.9.4      :: a named version
```

**Uninstall** (lists what it will remove first):

```bat
forge-gtv uninstall                 :: asks: keep my settings, or clean uninstall
forge-gtv uninstall --clean         :: remove EVERYTHING: task, program, settings, data, logs, folder
forge-gtv uninstall --clean --backups --yes
```

Windows cannot delete a program while it runs; when the uninstaller *is* the installed program, the files are removed a few
seconds after the window closes **(untested)**. Option B needs an administrator window (it deletes the scheduled task).

## 11. Permission rules to follow

1. **One account per install** — a normal user (A) or the administrator + SYSTEM pair (B).
2. **Match the window to the install.** For B, open an **administrator** Command Prompt (*Start → type cmd → right-click → Run as
   administrator*) for `start/stop/restart/rollback/uninstall`. For A, use a normal window — an administrator window can create
   files your normal account then cannot change.
3. **Do not run `forge-gtv run` by hand while the task is running** (two bots on one token fight each other). Stop the task first.
4. **`shared\` holds secrets.** The installer restricts it; check with `icacls "C:\ProgramData\forge-gtv\shared"` (only SYSTEM,
   Administrators and you). To restore it (administrator window):
   ```bat
   icacls "C:\ProgramData\forge-gtv\shared" /inheritance:r /grant:r "SYSTEM:(OI)(CI)F" /grant:r "BUILTIN\Administrators:(OI)(CI)F" /grant:r "%USERNAME%:(OI)(CI)F"
   ```
5. **Don't open port 8787 to the internet.** Open only 8080 if you stream video. (Remote access to the panel, if you turn it on, is for your own network or a VPN.)
6. **Video needs a normal, logged-in desktop session**, so the task must be the "log on" kind running as you.
7. **Keep the PC awake** if it should run all day: *Settings → System → Power → Screen and sleep → Never* (a sleeping PC stops the bot and the video).

## 12. Building the installer yourself

If you do not want to trust a prebuilt `.exe`, build it from the source (the *Source code (zip)* on the Releases page, or
**Code → Download ZIP** on GitHub):

1. Install **Rust** from <https://rustup.rs> (accept the offer to install the *Visual Studio C++ Build Tools*), then open a **new** PowerShell window.
2. Unzip the source, open the folder, double-click **`build-windows.bat`** (or run `powershell -ExecutionPolicy Bypass -File .\build-windows.ps1`).
3. It runs the tests, builds, and writes `dist\forge-gtv-setup-<version>-windows-x86_64.exe` and `dist\SHA256SUMS-windows.txt`
   (the file name on your own build; the Releases page names it `SHA256SUMS-windows-x86_64.txt`).
   The first build downloads and compiles dependencies and takes several minutes.

More detail: `BUILDING.md`. Alternative: `.github/workflows/release.yml` — pushing a tag such as `v3.9.7` makes GitHub build the Windows
and Linux installers.

## 13. Troubleshooting

| You see | Cause | Fix |
|---|---|---|
| Check says **DOES NOT MATCH** | incomplete or altered download | delete both files and download again from the Releases page |
| "Windows protected your PC" | unsigned program | **More info → Run anyway** (after checking the hash), or Properties → Unblock |
| The console window closes instantly | run from Explorer with no arguments | it waits for Enter; if it still vanishes, run it from PowerShell to read the message |
| `could not create the scheduled task` | start-up task without administrator rights | re-run **as administrator**, or choose *When I log on* |
| `Access is denied` creating a logon task | local policy | re-run as administrator (choose *When I log on*), or use the Startup-folder shortcut (Part 3, Option C) |
| `… overlaps the folder this installer is running from` | install folder contains the installer | run it from Downloads; install elsewhere |
| Panel does not open at all | bot not running (option C: start it by hand), task not running, port busy | `forge-gtv status`, `forge-gtv logs`; use `http://127.0.0.1:8787/` |
| Panel says *"Open the admin panel as http://127.0.0.1:PORT or http://localhost:PORT …"* | you used another name or address in the browser (the PC's name, its IP, a reverse proxy) | type `http://127.0.0.1:8787/`, or switch on remote access (Part 4) |
| Panel unreachable from another PC | by default it answers on this PC only | Remote Desktop, an SSH tunnel, or turn on remote access (`forge-gtv admin-access show`) |
| Panel says "not available from this address" | remote access is off, or your address is not in the allowed list | `forge-gtv admin-access show`; allow your address |
| `address already in use` / `cannot listen on …` | 8787 / 8080 taken, or the bot is already running | change the port in *Settings*, or stop the other copy first |
| *Check token* shows a red ✘ | token pasted wrongly, with spaces, or reset since | press **Reset Token** in the Developer Portal, copy the new token, paste it again |
| `/gtv` does not appear in Discord | bot not invited with the link from Setup, bot not connected, or you lack Manage Server | Setup → *Check token* → the invite link; check the header says connected; give Discord a minute; see **Discord access** in Settings |
| `/gtv start` works but nothing is posted | the bot cannot see or write in that channel | Part 5, step 7: allow View Channel, Send Messages, Embed Links, Read Message History for the bot |
| Scoreboard posts but there is no kill feed | `games.log` not set, not readable, or `g_logsync` not set | Part 7; *Servers → Test connection* names the problem |
| Kill feed arrives late or in bursts | the game server buffers its log | `set g_logsync "2"` (or `1`), restart the game server |
| `UDP status: no answer` | wrong host/port or firewall | check the address; allow UDP 27960 on the game server |
| `games.log … cannot be read` | path wrong, `g_log` unset, or permissions | Part 7; test with **Test connection** |
| Bot stops when you log off | logon task | by design; use Option B (no video) for a headless bot |
| `forge-gtv status` / `start` says *Access is denied* | Option B install, normal window | open an **administrator** Command Prompt |
| Log says `Disallowed gateway intents` / panel shows a yellow note about the Message Content Intent | the chat relay (Discord→game) is on for a server but the bot application does not have the *Message Content Intent* switched on | Developer Portal → your application → **Bot** → Privileged Gateway Intents → switch on **Message Content Intent** → Save, then *Setup → Reconnect to Discord*. Or untick the relay on the server |
| Video is black | session locked, window minimised/hidden, or SYSTEM task | stay logged in and unlocked; use *When I log on* |
| Video check: **web player — no "web" section** | web player switched off | *Settings → Run the video web player* (Part 8) |
| `ffmpeg … gdigrab not available` | not a full ffmpeg build | install gyan.dev *full* and put it on `PATH` |
| Warning "…cannot run at the same time" about several servers with video | on Windows all game clients share one desktop | broadcast one video at a time; use Linux for several at once |
| `/gtv rcon` is not in Discord's command list | no server has it on **with** the rcon password, or no admin role is chosen, or the bot is not connected | do both parts of Part 8's rcon section (the panel's *Configuration problems* says which is missing); give Discord a few seconds |
| `/gtv rcon` says *Only the people and the server-admin role chosen…* | you are not on the people list and do not hold the chosen role | add yourself in Settings → Rcon commands from Discord, or get the role (Manage Server is not enough) |
| `/gtv rcon` says *refused the rcon password* / *did not answer* | wrong `rconpassword`, or the game server is down / the address or port is wrong | compare the password with `server.cfg`; *Servers → Test connection* |
| No map picture in the scoreboard | no Public URL, no picture found for that map, or pictures switched off | *Branding → Map pictures → Find the picture* says which; set *Settings → Public URL*; point *Map pictures folder* at the folder with the `.pk3` files |
| Antivirus quarantines the file | heuristic on unsigned program | add an exception, or build it yourself (Part 12) |

Still stuck? Run `forge-gtv check-config`, `forge-gtv check-servers`, `forge-gtv check-stream`, and `forge-gtv logs -n 100`, and send the
output (read it through first and remove anything private), plus your Windows version.

---

## License and disclaimer

The same notice is in the admin panel (*Settings → About*):

![About The Forge GTV in the panel](docs/img/panel-about.png)

The Forge GTV is **free software** released under the **GNU General Public License, version 3 or later** (`LICENSE`; run
`forge-gtv license` to read the notice). It comes with **NO WARRANTY** — you use it at your own risk. It is an independent
community project, **not affiliated with or endorsed by** Frozen Sand / the Urban Terror developers or Discord Inc.; those names
are trademarks of their owners. Urban Terror itself is **not** included — you install the game yourself. Player chat is never
posted to Discord and is hidden on the video. Source code, contribution rules and third-party notices are in the project
repository (`README.md`, `CONTRIBUTING.md`, `THIRD-PARTY-NOTICES.md`).
