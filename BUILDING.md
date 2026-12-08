# Building The Forge GTV from the source

You do not need this to *use* the bot: download the installer from the Releases page. This is for compiling it yourself, or for
making your own release from a fork.

## Option 1: let GitHub compile it (no tools needed on your computer)

1. Fork the repository (or use your own copy) and open its **Actions** tab. If GitHub shows *I understand my workflows, go ahead and
   enable them*, press it.
2. Choose the workflow **release** → **Run workflow**.
3. Type a tag such as `v3.9.5` to build **and publish a Release**, or leave the box empty to only build.
4. Wait for the two builds (Linux and Windows, roughly 10–20 minutes the first time). Download the files from the **Releases** page,
   or, for an empty-tag run, from **Artifacts** at the bottom of the finished run.

Pushing a tag that starts with `v` (`git tag v3.9.5 && git push origin v3.9.5`) does the same thing. The Linux file is built on
Ubuntu 22.04 (needs glibc 2.35 or newer). **The Windows installer has not been tested on a real Windows machine.**

## Option 2: compile on your own computer

Both systems need **Rust 1.89 or newer** (the stable toolchain from <https://rustup.rs>; `rustup update stable` brings an old one up to date) and **git**. The
minimum is written in `Cargo.toml` (`rust-version`); an older Rust stops with a message that says so.

* **Windows:** also install the **Visual Studio Build Tools** with the *Desktop development with C++* workload (this gives Rust its
  linker and C compiler). You do **not** need NASM or CMake.
* **Linux:** a C compiler and linker (`sudo apt install build-essential` on Debian/Ubuntu).

```
git clone https://github.com/Aciddrop75/Forge-GTV.git      # or your own fork
cd Forge-GTV
cargo build --release        # the program: target/release/forge-gtv  (forge-gtv.exe on Windows)
cargo test --release         # optional: runs the tests
```

On Windows you can instead run `build-windows.bat` (or `build-windows.ps1`) in the folder: it builds, runs the tests (a failing test is
only a warning) and leaves the installer in `dist\`.

The first build downloads and compiles the dependencies and takes several minutes. The file you get is the bot itself; run
`forge-gtv --help` for its commands. `tools/release.sh` (Linux only) runs the tests and writes the installer and checksum into `dist/`;
with `cargo-zigbuild` and `ziglang` installed it builds against glibc 2.17, so the file runs on much older Linux systems than the one
GitHub builds (that path was not run for this version). Without them it uses the glibc of the machine it runs on.

**Checksum file names differ by where the file came from:** a release on GitHub carries `SHA256SUMS-linux-x86_64.txt` and
`SHA256SUMS-windows-x86_64.txt`; your own builds write `dist/SHA256SUMS` (`tools/release.sh`) and `dist\SHA256SUMS-windows.txt`
(`build-windows.ps1`). The content is the same kind: `<hash>  <file name>`.

## Making a new version

1. Change `version` in `Cargo.toml` and `RELEASE_DATE` in `src/version.rs`, and replace the old version number in the guides
   (`grep -rn "3\.9\.4" --include=*.md .` finds them). Add the entry to `CHANGELOG.md`.
2. Run `cargo test`, `cargo clippy` and `cargo audit`. Do **not** run `cargo fmt` over the whole project: it is not formatted
   with rustfmt, and doing so rewrites almost every line.
3. Redraw the pictures that show the version: `node tools/diagram_shots.js` (the diagrams). The admin-panel and terminal pictures
   are taken from a real running copy — how is written at the top of `tools/panel_shots.js` and `tools/term_shots.js`
   (`tools/capture_cli.py` records the real terminal output they draw). They need Node with the `playwright` package and Chrome.
4. Commit and push, then run the **release** workflow (Option 1).

## If a Windows build fails

Copy the first red `error` line and the few lines under it and send them to whoever maintains the project. Two known causes:
a missing *Desktop development with C++* workload (error mentions `link.exe` or `cl.exe`), and an old Rust (`rustup update`).
