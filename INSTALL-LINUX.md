# The Forge GTV — Linux install guide

**Owner: [TFG]Aciddrop** · Version 3.9.7 · Linux 64-bit (x86-64)

> Looking for Windows? See `INSTALL-WINDOWS.md`. · Free software under the GNU GPL v3 or later, no warranty — see the end of this guide.
>
> **About the pictures.** Pictures of the admin panel and the terminal pictures marked "real output" were taken from this
> exact version running (the sample password and the address `203.0.113.10`, which is reserved for examples and belongs to
> nobody, are throw-away values). Diagrams are drawings. The **red numbered circles** were added to point at things, and the
> text refers to them as ①, ②, ③ …
>
> **What was checked.** The download check, the installer, the admin panel, adding a game server and the command-line checks
> were run for real on Ubuntu 24.04 with this version. **Not checked by the author:** a live Discord server (the steps in
> Part 5 follow Discord's own pages, which can change), other Linux distributions, and the package names for Fedora, Arch and
> openSUSE. If something on your screen differs from this guide, trust your screen and see Part 12.

![The whole install in 7 steps](docs/img/dia-roadmap-linux.png)

## What you need before you start

| You need | Details |
|---|---|
| **A 64-bit Linux computer** | Your own PC or a server. It must run **glibc 2.35 or newer** (see the box below). |
| **systemd** | Only for the choices "Just me" and "Always on" (Part 1). Every distribution in the box below has it. |
| **Your Urban Terror server's address** | The IP address or name, and the UDP port (27960 unless you changed it). |
| **Access to the server's `games.log`** | Needed for the live kill feed. Without it you still get the scoreboard. |
| **A Discord account** that may add a bot to your Discord server | You need the **Manage Server** permission there. |
| **About 15 minutes** | Longer if you also set up video (Part 8). |

You do **not** need Python, Rust, a database or a root login.

> **Is my Linux new enough?** The installer is built on Ubuntu 22.04, so it needs **glibc 2.35 or newer**. Check yours:
> `ldd --version` — the first line ends with the version, for example `2.39`.
> **New enough:** Ubuntu 22.04 and newer, Debian 12 and newer, Fedora 36 and newer, Arch Linux.
> **Too old:** Ubuntu 20.04, Debian 11, and Rocky / AlmaLinux / RHEL 9 (glibc 2.34). On those, build the program yourself:
> see `BUILDING.md`. (Only Ubuntu 24.04 was tried while writing this guide.)

## The 10-minute path

To get it working without video and without starting at boot, do steps 1–7 and skip everything marked *(more)*.

| Step | Do this | Needs sudo? |
|---|---|---|
| 1 | Pick how to install (Part 1) | – |
| 2 | Download, check, run the installer (Parts 2–3) | only for "Always on" |
| 3 | Open the panel and sign in (Part 4) | no |
| 4 | Connect Discord (Part 5) | no |
| 5 | Add your game server and kill feed (Part 6) | no |
| 6 | Prepare `server.cfg` (Part 7) | – |
| 7 | In Discord type `/gtv start` (Part 7) | – |

Video, firewall, upgrading and troubleshooting come after (Parts 8–12).

---

## 1. Choose how to install (the only real decision)

![Which install should I pick?](docs/img/dia-account-linux.png)

* **A — "Just me" (recommended):** run the installer as your normal user, no `sudo`. The bot is a *user service* that starts
  when you log in.
* **B — "Always on":** run the installer with `sudo` **from your normal account**. The bot is a *system service* that starts
  at boot, but still runs as **you**, not as root.
* **C — "By hand":** the installer registers nothing and you start the bot yourself. Good for a first try. (Also what you get
  automatically when the computer has no systemd.)

**Never** run the installer from a root login (`su -`, a root SSH session): the service would run as root.
Use `sudo ./installer` from your own account if you want B.

## 2. Download and check the installer

**① Get two files from the Releases page.** In a browser open <https://github.com/Aciddrop75/Forge-GTV/releases>, open the newest
release (top of the list), scroll to **Assets** and download the two **Linux** files:

![Which files to download](docs/img/dia-release-download.png)

* `forge-gtv-setup-3.9.7-linux-x86_64` — the installer (the number is the version you downloaded).
* `SHA256SUMS-linux-x86_64.txt` — its checksum, to prove the download is complete and untampered.

Put both in your **Downloads** folder — **not** in the folder you will install to (the installer refuses that).

**A server with no browser?** Download them on your own computer and copy them over
(`scp forge-gtv-setup-3.9.7-linux-x86_64 SHA256SUMS-linux-x86_64.txt you@your-server:Downloads/`), or on the server use
`wget` with the link you get from the Releases page (right-click a file → *Copy link address*):

```bash
mkdir -p ~/Downloads && cd ~/Downloads
wget https://github.com/Aciddrop75/Forge-GTV/releases/download/v3.9.7/forge-gtv-setup-3.9.7-linux-x86_64
wget https://github.com/Aciddrop75/Forge-GTV/releases/download/v3.9.7/SHA256SUMS-linux-x86_64.txt
```

**② Check it and make it runnable** (in a terminal):

![Check the download, make it executable, run it](docs/img/term-download.png)

1. **①** `cd ~/Downloads`, then `sha256sum -c SHA256SUMS-linux-x86_64.txt`. It must print the file name followed by **`OK`**.
   If it says **`FAILED`**, delete both files and download again — do not run it.
2. **②** `chmod +x forge-gtv-setup-3.9.7-linux-x86_64` (this makes the file runnable).
3. **③** Run it with `./forge-gtv-setup-3.9.7-linux-x86_64` (Part 3).
   If it says `Permission denied` even after `chmod`, the folder may be mounted `noexec`: copy the file into your home folder
   and run it from there.

## 3. Run the installer

### Option A — normal user, no sudo

```bash
cd ~/Downloads
./forge-gtv-setup-3.9.7-linux-x86_64
```

This is the real output. (It was run on a machine without a user service, so there the answer to ② was **3**; **on your
machine just press Enter at ②**.)

![Installer questions and final screen](docs/img/term-installer.png)

1. **① Install directory** — press Enter for `~/forge-gtv` (shown with your real home folder).
2. **② How should the bot start?** — press Enter for **2) User service**.
3. **③ Admin panel port** — press Enter for `8787`. Change it only if another program already uses 8787.
4. **④ Video tools** — this question appears only if `Xvfb`, `xdotool` or `ffmpeg` is missing. It says what they are for.
   They are needed for **spectator video only** — the scoreboard and kill feed work without them. Press Enter to install them
   (about 100–300 MB; `sudo` asks for your password), or type **2** to skip; you can do it later with
   `forge-gtv install-video-deps`. A failure here never stops the install.
5. **⑤ The panel address**, `http://127.0.0.1:8787/`.
6. **⑥ The password — write it down now; it is shown only once.** You can change it later in the panel (Settings).

With option 2 you will also see `service registered and started`, and a note about *linger* (next box). The installer then
tries to open the panel in your web browser; on a server with no browser nothing opens — that is fine, go to Part 4.

> **Keep it running after you log out (linger).** A user service stops when your last login ends, unless you run once:
> `sudo loginctl enable-linger "$USER"`. This is the only Option-A step that needs `sudo`, and it is optional.
>
> **"Failed to connect to bus"** from `systemctl --user` means you reached your account with `su` or `sudo -i`.
> Log in normally (a fresh SSH session or the console) and try again.
>
> **Harmless browser messages in the terminal.** When the installer opens the panel, your browser may print its own complaints
> into the same window — for example, Firefox installed as a *snap* on Ubuntu prints `Failed to mkdir …/ibus/bus`,
> `IBUS-WARNING` or `failed to commit changes to dconf … AppArmor`. They come from Firefox, **not from The Forge GTV**, and
> change nothing. Ignore them and open `http://127.0.0.1:8787/`, or add `--no-open` to the installer command.

**Check that the bot is running:** `~/forge-gtv/forge-gtv status`.

### Option B — system service with sudo *(more)*

```bash
cd ~/Downloads
sudo ./forge-gtv-setup-3.9.7-linux-x86_64
```

Answer: Enter for `/opt/forge-gtv`, Enter for **1) System service**, Enter for port `8787`. What it does:

| What | Where | Owner |
|---|---|---|
| Program files | `/opt/forge-gtv/releases/<version>/` | **root**, read-only for others (nobody can tamper with the program) |
| Settings, data, logs | `/opt/forge-gtv/shared/` | handed to **your account**, because the bot runs as you and must write here |
| Service | `/etc/systemd/system/forge-gtv.service` (`User=you`) | root; enabled and started, restarts on failure, starts at boot |
| Launcher | `/opt/forge-gtv/forge-gtv` | – |

Check: `ps aux | grep forge-gtv` shows the bot running as **your** user, not root.

### Option C — no service *(more)*

Choose **3) Don't register anything**. **The bot is then not running yet** — start it yourself, and keep it running while
you use it (the panel and Discord only work while it runs):

```bash
~/forge-gtv/forge-gtv run                           # foreground; Ctrl+C stops it
nohup ~/forge-gtv/forge-gtv run >/dev/null 2>&1 &   # or run it inside tmux / screen
```

### Unattended install *(more)*

`--yes` asks nothing and takes the defaults for whatever you do not pass.

```bash
read -rs FORGE_GTV_PASSWORD && export FORGE_GTV_PASSWORD      # type the password; nothing is echoed
./forge-gtv-setup-3.9.7-linux-x86_64 install --yes --service user --dir "$HOME/forge-gtv" --no-open
sudo --preserve-env=FORGE_GTV_PASSWORD ./forge-gtv-setup-3.9.7-linux-x86_64 install --yes --service system --dir /opt/forge-gtv --no-open
./forge-gtv-setup-3.9.7-linux-x86_64 install --dry-run --yes --service user     # show what would happen, change nothing
```

Options: `--dir`, `--service system|user|none`, `--admin-port N`, `--password P`, `--existing upgrade|clean|fresh`,
`--no-open`, `--no-video-deps`, `--dry-run`, `--yes`. Prefer the `FORGE_GTV_PASSWORD` environment variable to `--password`:
a password typed after `--password` shows in the process list and your shell history. Without either, a random password is
generated and printed once. With `--yes` the video tools are installed only if the installer runs as root (or `sudo` works
without a password); otherwise it prints the commands and carries on.

## 4. Open the admin panel and sign in

On the **same machine**, open **http://127.0.0.1:8787/** in a browser (type exactly that, or `http://localhost:8787/`) and
enter the password from the installer.

![Sign-in page](docs/img/panel-login.png)

**① type the password, ② Sign in.** You land on the Dashboard. The yellow label **"Discord: no token"** at the top is
normal for now. The *Getting started* list ticks itself off as you go:

![Dashboard with the Getting started checklist](docs/img/panel-dashboard.png)

**Panel will not open?** With option C the bot has to be started first (Part 3). Otherwise run
`~/forge-gtv/forge-gtv status` and `~/forge-gtv/forge-gtv logs`.

**Server with no screen or browser (the usual case):** from **your own computer** open an SSH tunnel, leave it running, and
browse to `http://127.0.0.1:8787/` on your computer:

```bash
ssh -L 8787:127.0.0.1:8787 you@your-server
```

By default the panel answers on the bot's own machine only, which is the safest setting. It also **refuses a request that
arrives under another name**: open it as `127.0.0.1` or `localhost` — typing the server's address or a host name in the
browser, or putting a reverse proxy in front, gives *"Open the admin panel as http://127.0.0.1:PORT …"* (a protection
against websites that try to talk to the panel behind your back).

![Settings → Who can open this panel](docs/img/panel-access.png)

**Want to open it straight from your own computer, without a tunnel?** Switch on *remote access*: panel →
**Settings → Who can open this panel → Let other computers open the panel…** (or, on the server,
`forge-gtv admin-access remote --allow <your-address>` and then `forge-gtv restart`). You must type your password again and
choose a **new password of 12+ characters**; list your own address(es) so nobody else can even try. The panel speaks plain
HTTP, so use it over a VPN, an SSH tunnel or an HTTPS reverse proxy, and never forward port 8787 on your router. To undo it:
**Back to this computer only** (takes effect at once), or `forge-gtv admin-access local`.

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

![Setup tab](docs/img/panel-setup.png)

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

![Add a game server](docs/img/panel-add-server.png)

* **① Key** — a short name, for example `main`. You pick the server by this name in Discord.
* **② Host** — the game server's IP address or name. The **Game port (UDP)** next to it is 27960 unless you changed it.
* **③ Where is games.log?** (the file that gives the live kill feed)
  * *None* — scoreboard only, no kill feed.
  * *On this machine (a file path)* — the game server runs on this computer. Use **④ Browse…**.
  * *On another machine (over SFTP)* — pick a saved SSH login or **+ New SSH connection…**, then **Browse…** on that machine.
* Press **Test connection**. It shows the same rows as `forge-gtv check-servers`: **UDP status** must be `ok` (the game server answered), and **games.log** says whether the file was found and can be read. Fix any **PROBLEM** (each has a hint), then **Save**.

### Use Browse… instead of typing

![File picker](docs/img/panel-browse.png)

**①** shows the folder you are in — **Up** and **Home** move around, or type a folder and press **Go**. **②** Folders open when
clicked; click the file you want (double-clicking chooses it). **③ Choose this file** fills the path in for you. No typing means
no typos; the box under ① filters by name.

If you type a path with a misspelled folder, the picker offers the folder it thinks you meant. It only lists names; it never
opens file contents. For SFTP the first connection shows the host's fingerprint for you to approve; a **key file**
(`chmod 600`, readable by the bot's user) is safer than a password.

## 7. Prepare the Urban Terror server, then start the broadcast

In the game server's `server.cfg`:

```
set g_log "games.log"
set g_logsync "2"        // 2 = continuous: every line is written at once, so the kill feed is live
set g_loghits "1"        // needed for headshot markers
```

Then **restart the game server** so it reads them. (`g_logsync "2"` is the value documented for Urban Terror 4.1 and 4.2. If
your kill feed still arrives late or in bursts, the game is buffering the log — try `1`.) On Linux `games.log` is normally
`~/.q3a/q3ut4/games.log` of the user running the game server.

* **Same machine:** the bot's user must be able to **read** the file. If the game server runs as another user, run
  `chmod o+r` on the file (or share a group), or use SFTP with that user's login.
* **Different machine:** use SFTP (Part 6).

**Now in Discord**, in the channel where the scoreboard should appear, type **`/gtv start`**, pick your server, and send. (Typing
`/gtv` shows the command list. Optional: `delay:` is the anti-ghosting delay in seconds, `stream:True` adds video — Part 8.)
**What you should see within a few seconds:** the bot posts a scoreboard message with the map and the players, which updates by
itself, and — if you gave it a `games.log` — a live feed message with kills and events. Use `/gtv stop` to end it, `/gtv list`
to see everything that is running. You can also start a broadcast from the panel: **Dashboard → Start a broadcast from here**
(it needs the channel's ID: with Developer Mode on, right-click the channel → *Copy Channel ID*).

If `/gtv` is missing or nothing is posted, see Part 12.

---

## 8. Spectator video (optional)

![How the spectator video works](docs/img/dia-video-linux.png)

A hidden Urban Terror client joins your server as a **spectator** (it never picks a team), ffmpeg records it, and the
bot serves a web player to your viewers — delayed on purpose so nobody can use it for ghosting.

**Install the tools** — the installer offers this (Part 3, ④), or run it any time:

```bash
forge-gtv install-video-deps          # asks first; uses sudo if you are not root
```

It installs **Xvfb** (the virtual screen — this is what makes it work *headless*, on a server with no monitor or desktop),
**xdotool** (presses the camera keys), **ffmpeg**, and the libraries the game client loads (software OpenGL, SDL 1.2,
OpenAL). Debian/Ubuntu (`apt-get`) was tried for real; Fedora/RHEL, Arch and openSUSE use the package names below but were
not run. By hand:

```bash
# Debian / Ubuntu
sudo apt-get install ffmpeg xvfb xdotool libgl1-mesa-dri libsdl1.2debian libopenal1
# Fedora (ffmpeg comes from RPM Fusion: https://rpmfusion.org/Configuration - Fedora's own build has no H.264 encoder)
sudo dnf install ffmpeg xorg-x11-server-Xvfb xdotool mesa-dri-drivers SDL openal-soft
# Arch
sudo pacman -S --needed ffmpeg xorg-server-xvfb xdotool mesa sdl12-compat openal
```

`ffmpeg` must be a *full* build (snap/"minimal" builds often lack the screen-capture input; the Video check says so).
Then install the Urban Terror **client** and its game files somewhere the bot's user can read and run, for example `~/UrbanTerror43/`.

**Turn it on** — *Servers → edit → ☑ Enable spectator video for this server*:

![Spectator video settings](docs/img/panel-video-form.png)

1. **① UrT client program** — **Browse…** to the `Quake3-UrT…` file.
2. **② UrT folder (base_path)** — the folder that contains `q3ut4/` with the `.pk3` files (filled in for you when you pick the program).
3. **③ Video processing** — leave **CPU**. **Detect GPU & test encoders** runs a real test encode and recommends something (press **Use this**).
4. **④ Spectate keys** — default `Escape 4`. *Escape* clears the "join a team" menu, *4* is the spectate entry. If your
   server has **no** team menu, use just `4` (Escape would open the in-game menu).
5. **Send Escape after (seconds)** — default 60. Escape is sent that long after joining and after each map load; the
   other keys go out right away. `0` = all together.
6. Leave **Hide the in-game chat on the video** ticked: the hidden client then shows no public or team chat and no console
   notices, so nothing typed in the game reaches viewers. (Game chat is also never posted in the Discord live feed.)
7. Leave **Always stay a spectator** ticked (the bot moves itself out of a team if the server puts it in one).

**Turn on the web player and set its public address** — *Settings → Video web player*:

![Video web player settings](docs/img/panel-settings-player.png)

**① Run the video web player · ② Public URL** (the address your viewers will open, for example
`http://your-public-address:8080`) **· ③ Save.** If the bot says *restart needed*, use **Settings → Restart the bot**. Without ①
the Video check reports *"output is hls but there is no web section"*.

**Check it** — *Video → Run video check* walks the whole pipeline and names the first thing that is wrong:

![Video check, with two problems found](docs/img/panel-video-check.png)

Every row is a stage; each **PROBLEM** has a yellow "→ fix" hint. (A real result from a machine that did not have `xdotool`
installed and had not yet switched the web player on.) When every row is `ok`, start with `/gtv start … stream:True`.

### Letting viewers in — the one port that matters

![Which ports matter](docs/img/dia-network-linux.png)

* Open **8080/tcp** (needs root): `sudo ufw allow 8080/tcp` (Ubuntu) or
  `sudo firewall-cmd --permanent --add-port=8080/tcp && sudo firewall-cmd --reload`.
* Friends outside your network also need your **router** to forward TCP 8080 to this machine. A LAN address such as
  `http://10.0.0.5:8080` works only for people on the same network (the Video check tells you).
* **8787** (the admin panel) stays closed on your router and firewall. If you switched on remote access, open it only to your
  own address, or reach it through a VPN / SSH tunnel.

### Streaming several servers at once

You do **not** have to stop one broadcast to start another. In Discord type `/gtv start` once per game server — in different
channels, or all in the same channel (each gets its own scoreboard and feed, with the server's name in the title). Add
`stream:True` to each one that should have video; every video runs its own virtual screen, game client and encoder.
`/gtv list` shows everything that is running. With more than one server in a channel, add `server:<key>` to `/gtv stop`,
`/gtv delay`, `/gtv stream` and `/gtv cam`; `/gtv stop all:True` ends the whole channel.

**A different web port for each server (optional).** By default all videos use the one player port (8080). To give a server
a port of its own: *Servers → edit the server → Spectator video → **Player port for this server*** — for example `8081` for one
server and `8082` for the next — then **Save**. The port opens when that server's video starts and closes when it stops; the
Watch button in Discord points at it by itself. Open each port the same way as 8080:

```bash
sudo ufw allow 8081:8082/tcp          # Ubuntu; with firewalld: --add-port=8081-8082/tcp
```

(and forward the same ports on your router for viewers outside your network). If viewers reach a server's player under another
address — a reverse proxy, say — fill in **Player address for this server**. Leave both empty to keep using the shared port.

Things to know: every video needs a share of the CPU (roughly one to two cores each at 720p30 with CPU encoding — an estimate,
not measured; the GPU option or a lower resolution/frame rate reduces it). Keep the default silent audio; two videos with real
PulseAudio sound need a separate sink each. *Settings → Configuration problems* (or `forge-gtv check-config`) names a port used
twice, or two servers that would write their video to the same place.

### Map pictures in the scoreboard

The scoreboard shows the level picture of the map being played, cut to one square (320 × 320 by default, so several
broadcasts in one channel stay tidy). Nothing to install: the bot reads the picture from the game folder of your video client
(`q3ut4`, loose `<map>.jpg` files or the maps' `.pk3` files), or from *Servers → edit → More options → **Map pictures folder***
(press **Browse…** to pick it) if the game is on another machine. Discord fetches the picture from your web address, so
**Settings → Public URL must be set** (the same address the logo uses; port 8080 open as above). Test it in *Branding → Map
pictures → Find the picture*. Size (128–640) and *crop / pad* are on the same card. The picture shows a few seconds after a map
starts; a map without one shows none.

### Permissions for video — user vs sudo

* Everything in video runs as the **service's user** (you, in both A and B). It must be able to *write* in
  `shared/stream/` (the installer prepared it) and *read/execute* the game client and its files.
* **GPU encoding (Intel/AMD, VAAPI):** the bot's user must be allowed to open `/dev/dri/renderD*`. If detection says
  "cannot open": `sudo usermod -aG render,video "$USER"`, then restart (user service: log out and in, or
  `systemctl --user restart forge-gtv`). NVIDIA (NVENC) needs only the driver (`nvidia-smi` must work).
* **"the X display is not reachable" / client restarts every 30 s:** Xvfb is missing, or an old `/tmp/.X<n>-lock` /
  `/tmp/.X11-unix/X<n>` left by an earlier run **with sudo** belongs to root. The bot skips such display numbers by itself
  and prints Xvfb's last lines in the log. To clean up manually (only if no desktop session is running here):
  `sudo rm -f /tmp/.X*-lock /tmp/.X11-unix/X*`, and check `which Xvfb`.
* `libEGL warning: failed to open /dev/dri/card0: Permission denied` in the Xvfb log is **harmless** (no GPU on a virtual screen).

### Game sound on the video

In the server's video settings choose **Sound on the video → Game sound** and Save. The bot then gives that server its own
private PulseAudio sink when the video starts; the game plays into it and the stream records it — nothing is played aloud and
no sound card is needed. It needs PulseAudio:

```
sudo apt-get install pulseaudio pulseaudio-utils      # Debian/Ubuntu (Fedora: sudo dnf install pulseaudio pulseaudio-utils)
```

(`forge-gtv install-video-deps` offers these too.) Then **stop and start the video** (the setting is read when it starts). The log says
at every start what it does with sound: `sound: off …` means the setting is still *No sound* for that server. Press **Check this
machine** next to the setting, or **Video → Test the stream**, to see that it is ready. If sound cannot be set up the video still
runs, silent, and the log says why.

### Admin commands from Discord — rcon

Off until you switch it on. In the panel: **Servers → edit → More options** — enter the server's **rcon password** and tick *Let the
Discord server-admin role run rcon commands* (it is greyed out until the password is there); then **Settings → Rcon commands from
Discord** — add the **people** who may use it (paste a Discord user id and press *Add this id*, or search by name) and/or press
*Load roles from Discord* and tick an admin role, then **Save**. In Discord, those people and members of that role get
`/gtv rcon cyclemap`, `slap`, `kick`, `bigtext` and `ban` (a ban needs a reason). With more than one server switched on, you pick
the server from a drop-down first. Nothing else can be sent; answers are private to the person who ran it. Everyone chosen can
kick and ban, so keep the list small. Details and safeguards: `README.md`.

## 9. Day-to-day commands

Use the launcher in your install folder (`~/forge-gtv/forge-gtv` or `/opt/forge-gtv/forge-gtv`); alias it or add it to `PATH`.
Real output of three of them:

![check-config, check-servers and logs](docs/img/term-commands.png)

**①** `check-config` lists configuration problems in plain words. **②** `check-servers` tries the real connections.
**③** Here it reports a problem *on purpose*: no game server was running where this picture was taken, so UDP got no answer
(the hint underneath says what to check), while the `games.log` file was found. With your real server running, that line says
`ok`. **④** `logs -n 4` shows the last four log lines.

| Command | What it does | sudo needed? |
|---|---|---|
| `forge-gtv status` | is it running? | no |
| `forge-gtv start` / `stop` / `restart` | control the service | A: no · **B: yes** (`sudo /opt/forge-gtv/forge-gtv restart`) |
| `forge-gtv logs -n 100` / `logs -f` | show / follow the log | no |
| `forge-gtv check-config` | list configuration problems in plain words | no |
| `forge-gtv check-servers` | test the game server connections (UDP + games.log) | no |
| `forge-gtv check-stream` | walk the video pipeline | no |
| `forge-gtv check-gpu` | detect GPUs and test-encode | no |
| `forge-gtv reset-admin-password` | new panel password (printed), then restart | run it **as the service's user** |
| `forge-gtv admin-access show` | who may open the panel | no |

`status` says "no service is registered" with Option C — that is expected. Service output:
`journalctl --user -u forge-gtv -f` (A) or `journalctl -u forge-gtv -f` (B).

**Forgot the panel password?**

```bash
~/forge-gtv/forge-gtv reset-admin-password && ~/forge-gtv/forge-gtv restart                 # Option A
/opt/forge-gtv/forge-gtv reset-admin-password && sudo /opt/forge-gtv/forge-gtv restart      # Option B
```

The new password is printed once. To choose it yourself, set `FORGE_GTV_PASSWORD` first (see the unattended install).

## 10. Upgrade, roll back, uninstall

**Updates by themselves (from 3.9.7).** The bot looks at the GitHub Releases page a minute after it starts and then every
6 hours. When there is a newer version it downloads the installer, checks it against the release's `SHA256SUMS` file, runs it
once to see that it starts, puts it in `releases/<version>/`, makes it current and restarts into it. It waits while any
broadcast is running, because a restart ends them. Your config, data and logs are not touched. In the panel: **Settings →
Updates** shows what is installed and what is out, with **Check now**, **Update now** and two switches (look by itself,
install by itself). From the command line: `~/forge-gtv/forge-gtv update --check` (only look) or `… update` (install, then
`… restart`). Option B (installed with `sudo`): the bot may not write its own `releases/` folder, so it only tells you;
install with `sudo /opt/forge-gtv/forge-gtv update && sudo /opt/forge-gtv/forge-gtv restart`.

**Upgrade by hand.** Download the newer installer (Part 2) and run it **the same way you installed** (with `sudo` for B, without for A).
It finds the install and asks: **1) Upgrade** (keeps config, data, logs, service — recommended) · **2) Clean reinstall** (old
folder moved to `<folder>.bak-<timestamp>`) · **3) Abort**.

**Roll back:** `~/forge-gtv/forge-gtv rollback` (previous version) or `… rollback 3.9.4` (a named one). Option B: `sudo /opt/forge-gtv/forge-gtv rollback`.

**Uninstall** (it lists what it will remove first):

```bash
~/forge-gtv/forge-gtv uninstall              # asks: keep my settings, or clean uninstall
~/forge-gtv/forge-gtv uninstall --clean      # remove EVERYTHING: service, program, settings, data, logs, folder
~/forge-gtv/forge-gtv uninstall --clean --backups --yes      # …and old .bak-* folders, no questions
```

Option B needs `sudo` (it removes `/etc/systemd/system/forge-gtv.service`). It refuses to touch a folder that is not a
The Forge GTV install and keeps any other files you put in it.

## 11. Permission rules to follow

1. **One account per install.** The service user must own `shared/` and be able to read the program (A: you own everything;
   B: root owns `releases/`, you own `shared/`).
2. **Never start the bot by hand as root** (`sudo ./forge-gtv run`) in an install that normally runs as you — it creates
   root-owned logs/stream files the service cannot write later. Use `sudo` only for service commands, installing, uninstalling.
3. **`config.json` is private (0600)** — it holds the Discord token and password hash. Do not `chmod` it open.
4. **Secrets from the environment:** put `DISCORD_TOKEN=…` (and `GTV_WEB_TOKEN=…`) in `shared/secrets.env` (`chmod 600`);
   the system service reads it automatically.
5. **Repair wrong ownership** (the usual cause of "permission denied" after mixing sudo and non-sudo):
   ```bash
   sudo chown -R "$USER": /opt/forge-gtv/shared     # Option B (use the service's user if different)
   chown -R "$USER": ~/forge-gtv/shared             # Option A (only if root once touched it)
   ```
   then `forge-gtv restart`.
6. **Open only 8080** (and only for video). Keep 8787 closed — or, if you use remote access, open it only to your own address.

## 12. Troubleshooting

| You see | Cause | Fix |
|---|---|---|
| `GLIBC_2.xx not found` when starting the installer | your Linux is older than the installer's build system (glibc 2.35) | use a newer distribution, or build from source — `BUILDING.md` |
| `sha256sum` says **FAILED** | incomplete or altered download | delete both files and download again from the Releases page |
| `sha256sum: … No such file` | the two files are not in the same folder | `cd` to the folder that holds both |
| Lines like `Failed to mkdir …/snap/firefox/…/ibus/bus`, `IBUS-WARNING`, `failed to commit changes to dconf … AppArmor` after the installer | Firefox (snap) printing its own warnings when the installer opened the panel | **Harmless — not from The Forge GTV.** Ignore them and open `http://127.0.0.1:8787/`, or use `--no-open` |
| `A system service needs root: run the installer with sudo …` | chose B without `sudo` | re-run with `sudo`, or choose the user service |
| `systemctl --user enable failed … Failed to connect to bus` | not a real login session | log in normally; or choose option 3 |
| `… overlaps the folder this installer is running from` | install folder contains the installer | run it from Downloads, install elsewhere |
| `The install directory must be an absolute path` | relative path typed | use `/opt/forge-gtv` or `~/forge-gtv` |
| `Permission denied` starting the installer | missing `chmod +x` or `noexec` mount | `chmod +x`; run from your home folder |
| Bot stops when you log out | user service without linger | `sudo loginctl enable-linger $USER` |
| Panel does not open at all | bot not running (option C: start it by hand), wrong machine or port | `forge-gtv status`, `forge-gtv logs`; unless remote access is on, the panel is this-machine-only → SSH tunnel (`forge-gtv admin-access show` tells you) |
| Panel says *"Open the admin panel as http://127.0.0.1:PORT or http://localhost:PORT …"* | you used another name or address in the browser (the server's IP, a host name, a reverse proxy) | type `http://127.0.0.1:8787/` (through the SSH tunnel), or switch on remote access (Part 4) |
| Panel says "not available from this address" | remote access is off, or your address is not in the allowed list | `forge-gtv admin-access show`; allow your address or use a tunnel |
| `address already in use` / `cannot listen on …` | 8787 / 8080 taken, or the bot is already running | `ss -ltnp \| grep -E '8787\|8080'`; change the port in *Settings*, stop the other program, or `forge-gtv stop` first |
| *Check token* shows a red ✘ | token pasted wrongly, with spaces, or reset since | press **Reset Token** in the Developer Portal, copy the new token, paste it again |
| `/gtv` does not appear in Discord | bot not invited with the link from Setup, bot not connected, or you lack Manage Server | Setup → *Check token* → the invite link; check the header says connected; give Discord a minute; see **Discord access** in Settings |
| `/gtv start` works but nothing is posted | the bot cannot see or write in that channel | Part 5, step 7: allow View Channel, Send Messages, Embed Links, Read Message History for the bot |
| Scoreboard posts but there is no kill feed | `games.log` not set, not readable, or `g_logsync` not set | Part 7; *Servers → Test connection* names the problem |
| Kill feed arrives late or in bursts | the game server buffers its log | `set g_logsync "2"` (or `1`), restart the game server |
| `UDP status: no answer` | wrong host/port, game server down, or a firewall blocks UDP | check the address; `nc -zvu host 27960` |
| `games.log … cannot be read` | wrong path, `g_log` unset, or permission | Part 7; test with **Test connection** |
| `cannot read config` / `permission denied` on `shared/…` | files owned by another user | Part 11, rule 5 |
| Log says `Disallowed gateway intents` / panel shows a yellow note about the Message Content Intent | the chat relay (Discord→game) is on for a server but the bot application does not have the *Message Content Intent* switched on | Developer Portal → your application → **Bot** → Privileged Gateway Intents → switch on **Message Content Intent** → Save, then *Setup → Reconnect to Discord*. Or untick the relay on the server |
| Video check: **web player — no "web" section** | web player switched off | *Settings → Run the video web player* (Part 8) |
| Video check: **xdotool not found** | package missing | `sudo apt-get install xdotool` |
| Video check: **write access** | stream folder owned by another user | the check prints the exact `chown` |
| `the X display is not reachable` / restarts every 30 s | Xvfb missing, or root-owned `/tmp/.X*-lock` | Part 8, permissions bullets |
| Video shows the team menu / bot is on a team | the server's join menu | keep *Always stay a spectator*; check *Spectate keys* (Part 8) |
| `/gtv rcon` is not in Discord's command list | no server has it on **with** the rcon password, or no admin role is chosen, or the bot is not connected | do both parts of Part 8's rcon section (the panel's *Configuration problems* says which is missing); give Discord a few seconds |
| `/gtv rcon` says *Only the people and the server-admin role chosen…* | you are not on the people list and do not hold the chosen role | add yourself in Settings → Rcon commands from Discord, or get the role (Manage Server is not enough) |
| `/gtv rcon` says *refused the rcon password* / *did not answer* | wrong `rconpassword`, or the game server is down / the address or port is wrong | compare the password with `server.cfg`; *Servers → Test connection* |
| No map picture in the scoreboard | no Public URL, no picture found for that map, or pictures switched off | *Branding → Map pictures → Find the picture* says which; set *Settings → Public URL*; point *Map pictures folder* at the folder with the `.pk3` files |
| `The player port 8081 for … cannot be used` | another program (or another server's player port) already holds it | pick a free **Player port for this server**, or `0` to share the main one; `ss -ltnp \| grep 8081` shows who has it |
| The video of server 2 opens on port 8080 / not on its own port | **Player port** left at `0`, or not saved | *Servers → edit → Player port for this server*, Save, start the video again |
| Server 2's player works on your PC but not for friends | its port is not open in the firewall / not forwarded | open and forward that port too (one per server) |
| `/gtv stop` says "Several servers are broadcasting in this channel" | more than one server in the channel | add `server:<key>`, or `/gtv stop all:True` |

Still stuck? Run `forge-gtv check-config`, `forge-gtv check-servers`, `forge-gtv check-stream` and `forge-gtv logs -n 100`, and
send the output (read it through first and remove anything private).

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
