# Security policy

## Supported versions

Only the latest release of The Forge GTV receives fixes.

## Reporting a vulnerability

Please **do not** open a public issue for a security problem. Use GitHub's **private vulnerability reporting**
(*Security → Report a vulnerability* on this repository) or contact the owner, **[TFG]Aciddrop**, privately.
Include the version (`forge-gtv version`), what you did, and what happened. You will get an answer as soon as the maintainers can.

## Scope notes

* The admin panel is designed for `127.0.0.1` only. While remote access is off it also refuses requests whose address bar names
  anything but `127.0.0.1`, `localhost` or `[::1]` (protection against DNS rebinding). Exposing it to a network without TLS is a
  configuration choice, not a vulnerability.
* The Windows build has never been run on a Windows computer (GitHub builds it, nobody has started it); please report Windows-specific
  problems as normal issues unless they expose secrets.
* Never post a Discord token, an RCON password or your `config.json` in an issue. If you did, reset the token in the Discord
  Developer Portal and change the password.

## Hardening checklist for people who run it

* Run the bot as an **ordinary user**, never as root or Administrator. The installer's per-user service does this.
* Keep the admin panel on `127.0.0.1` (the default). If you need it from elsewhere, use a VPN or an SSH tunnel, or put an HTTPS
  reverse proxy in front of it, and use a password of 12+ characters. Anyone who can sign in to the panel can choose which programs
  the video starts, so treat the panel password like the machine's password.
* Give the video player an access key (the panel makes one when you switch the player on) and open only the ports you use.
* Choose few people for `/gtv rcon`: everyone chosen can kick and ban.
* Give the admin password through the `FORGE_GTV_PASSWORD` environment variable, not `--password`: a command-line argument shows in
  the process list and the shell history.
* The configuration file holds the Discord token and the rcon passwords. The bot creates it readable by its owner only; keep it
  that way, and keep it (and its `.bak` copy) out of backups and folders other people can read.
* Keep the bot up to date: dependency advisories are checked on every push and weekly (`cargo audit`, exceptions with reasons
  in `.cargo/audit.toml`).
