// The Forge GTV - Copyright (C) 2026 [TFG]Aciddrop
// SPDX-License-Identifier: GPL-3.0-or-later
// This program comes with ABSOLUTELY NO WARRANTY; see the LICENSE file.

//! Updates: ask GitHub for the newest release, and install it in place.
//!
//! The newest release is read from the project's GitHub *Releases* page (`releases/latest`). Installing it downloads
//! the installer file for this system and the release's `SHA256SUMS` file, checks the download against it, runs the new
//! file once (`version`) to see that it starts and is the version it claims, puts it in `releases/<version>/` and
//! points `current` at it - the same layout the installer makes, so `forge-gtv rollback` goes back to the version
//! before. The configuration, data and logs in `shared/` are not touched. The bot then restarts into the new version.
//!
//! Only an installed copy (Linux, `<dir>/releases/<version>/forge-gtv`) whose `releases/` folder this account may
//! write updates itself. A system service installed with sudo has a root-owned `releases/`: there the panel says the
//! command to run. On Windows the check works, and the panel links the new installer.
//!
//! The settings (check by itself, install by itself) are kept in `<data_dir>/updates.json`, not in `config.json`: an
//! older version refuses a config with fields it does not know, and rolling back must keep working.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::app::App;
use crate::install::{Found, detect_existing, exe_name, installed_versions, point_current_at, semver_key};
use crate::version::VERSION;

pub const REPO: &str = "Aciddrop75/Forge-GTV";
const API_LATEST: &str = "https://api.github.com/repos/Aciddrop75/Forge-GTV/releases/latest";
/// Downloads are only taken from this repository's release files (GitHub sends them on to its file servers).
const DOWNLOAD_PREFIX: &str = "https://github.com/Aciddrop75/Forge-GTV/releases/download/";
/// The installer is about 30 MB; anything far bigger is not ours.
const MAX_DOWNLOAD: usize = 200 * 1024 * 1024;
/// The first check comes this long after start-up, then every `CHECK_EVERY`.
const FIRST_CHECK: f64 = 60.0;
const CHECK_EVERY: f64 = 6.0 * 3600.0;
/// A found update waits for the broadcasts to end (a restart ends them); it looks again this often.
const BUSY_RETRY: f64 = 600.0;
/// Old versions kept in releases/ for `forge-gtv rollback` (besides the current one).
const KEEP_OLD: usize = 3;

// ------------------------------------------------------------------------------------------ settings

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// Look for a new version by itself (at start-up and every 6 hours).
    pub auto_check: bool,
    /// Install a new version by itself, while no broadcast is running.
    pub auto_install: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { auto_check: true, auto_install: true }
    }
}

fn settings_path(data_dir: &str) -> PathBuf {
    Path::new(data_dir).join("updates.json")
}

pub fn load_settings(data_dir: &str) -> Settings {
    std::fs::read_to_string(settings_path(data_dir)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn save_settings(data_dir: &str, s: &Settings) -> Result<()> {
    let p = settings_path(data_dir);
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(&p, serde_json::to_string_pretty(s)?).with_context(|| format!("cannot write {}", p.display()))
}

// ------------------------------------------------------------------------------------------ releases

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub tag: String,
    pub page: String,
    pub published: String,
    pub notes: String,
    /// The installer for this system and its checksum file, if the release has them.
    pub installer: Option<Asset>,
    pub sums: Option<Asset>,
}

/// The file names the release workflow gives this system's installer and checksum list.
pub fn asset_names(version: &str) -> Option<(String, String)> {
    let plat = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "linux-x86_64",
        ("windows", "x86_64") => "windows-x86_64",
        _ => return None,
    };
    let ext = if cfg!(windows) { ".exe" } else { "" };
    Some((format!("forge-gtv-setup-{}-{}{}", version, plat, ext), format!("SHA256SUMS-{}.txt", plat)))
}

/// Read GitHub's answer for a release.
pub fn parse_release(json: &serde_json::Value) -> Result<Release> {
    let tag = json["tag_name"].as_str().context("GitHub's answer names no release")?.to_string();
    let version = tag.trim_start_matches(['v', 'V']).to_string();
    if semver_key(&version).is_empty() {
        bail!("the newest release is called `{}`, which is not a version number", tag);
    }
    let assets: Vec<Asset> = json["assets"].as_array().map(|a| a.iter().filter_map(|x| Some(Asset {
        name: x["name"].as_str()?.to_string(),
        url: x["browser_download_url"].as_str()?.to_string(),
        size: x["size"].as_u64().unwrap_or(0),
    })).collect()).unwrap_or_default();
    let (inst, sums) = asset_names(&version).unzip();
    let find = |n: Option<String>| n.and_then(|n| assets.iter().find(|a| a.name == n).cloned());
    Ok(Release {
        version, tag,
        // shown as a link in the panel: only ever a GitHub page
        page: json["html_url"].as_str().filter(|u| u.starts_with("https://github.com/")).unwrap_or("").to_string(),
        published: json["published_at"].as_str().unwrap_or("").to_string(),
        notes: json["body"].as_str().unwrap_or("").chars().take(20_000).collect(),
        installer: find(inst),
        sums: find(sums),
    })
}

/// Is `candidate` a later version than `current`?
pub fn is_newer(candidate: &str, current: &str) -> bool {
    semver_key(candidate) > semver_key(current)
}

/// The checksum a `SHA256SUMS` file gives for `name` (lines `<hex>  <name>`, the name may start with `*`).
pub fn checksum_for(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|l| {
        let mut it = l.split_whitespace();
        let (hash, file) = (it.next()?, it.next()?);
        (file.trim_start_matches('*') == name && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()))
            .then(|| hash.to_ascii_lowercase())
    })
}

/// A reqwest error with its causes ("error sending request" alone says nothing about a refused certificate or a
/// name that does not resolve).
fn why(e: &reqwest::Error) -> String {
    let mut text = e.to_string();
    let mut src = std::error::Error::source(e);
    while let Some(s) = src {
        let t = s.to_string();
        if !text.contains(&t) {
            text.push_str(": ");
            text.push_str(&t);
        }
        src = s.source();
    }
    text
}

fn http() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(format!("forge-gtv/{} (update check)", VERSION))
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|e| anyhow!("cannot set up the download: {}", e))
}

/// Ask GitHub for the newest release.
pub async fn latest() -> Result<Release> {
    let r = http()?.get(API_LATEST).header("Accept", "application/vnd.github+json").header("X-GitHub-Api-Version", "2022-11-28")
        .timeout(Duration::from_secs(20)).send().await.map_err(|e| anyhow!("could not reach GitHub: {}", why(&e)))?;
    let status = r.status();
    if status.as_u16() == 404 {
        bail!("GitHub lists no release for {} yet", REPO);
    }
    if status.as_u16() == 403 || status.as_u16() == 429 {
        bail!("GitHub is limiting how often this address may ask (HTTP {}); it is tried again later", status.as_u16());
    }
    if !status.is_success() {
        bail!("GitHub answered HTTP {}", status.as_u16());
    }
    let body = r.bytes().await.map_err(|e| anyhow!("GitHub's answer could not be read: {}", e))?;
    let json: serde_json::Value = serde_json::from_slice(&body).map_err(|e| anyhow!("GitHub's answer could not be read: {}", e))?;
    parse_release(&json)
}

async fn download(a: &Asset) -> Result<Vec<u8>> {
    if !a.url.starts_with(DOWNLOAD_PREFIX) {
        bail!("refusing to download {}: it is not a release file of {}", a.url, REPO);
    }
    if a.size as usize > MAX_DOWNLOAD {
        bail!("{} is too big ({} bytes)", a.name, a.size);
    }
    let mut r = http()?.get(&a.url).send().await.map_err(|e| anyhow!("download of {} failed: {}", a.name, why(&e)))?;
    if !r.status().is_success() {
        bail!("download of {} failed: HTTP {}", a.name, r.status().as_u16());
    }
    let mut body = Vec::new();
    while let Some(chunk) = r.chunk().await.map_err(|e| anyhow!("download of {} broke off: {}", a.name, why(&e)))? {
        if body.len() + chunk.len() > MAX_DOWNLOAD {
            bail!("{} is bigger than expected; stopped", a.name);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

// ------------------------------------------------------------------------------------------ installing

/// Where this copy is installed, if it is an installed copy that can update itself; otherwise why not.
pub fn install_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("cannot find the program's own file: {}", e))?;
    install_dir_of(&exe.canonicalize().unwrap_or(exe))
}

pub fn install_dir_of(exe: &Path) -> Result<PathBuf, String> {
    if cfg!(windows) {
        return Err("On Windows an update is installed with the new installer (the button below opens the release).".into());
    }
    let manual = || "This copy was not set up with the installer, so it cannot replace itself. Download the new installer from the release page and run it.".to_string();
    let rel_dir = exe.parent().ok_or_else(manual)?;
    let releases = rel_dir.parent().filter(|p| p.file_name().is_some_and(|n| n == "releases")).ok_or_else(manual)?;
    let dest = releases.parent().ok_or_else(manual)?.to_path_buf();
    if !matches!(detect_existing(&dest), Found::Install(_)) {
        return Err(manual());
    }
    let probe = releases.join(format!(".write-test-{}", std::process::id()));
    match std::fs::write(&probe, b"") {
        Ok(()) => {
            let _ = std::fs::remove_file(&probe);
            Ok(dest)
        }
        Err(_) => Err(format!("This account may not change {} (an install made with sudo). Install the update with: sudo {} update",
                              releases.display(), dest.join(exe_name()).display())),
    }
}

/// Put a downloaded, checked program file in place as `version` and make it current. `check` runs the new file and
/// returns what it printed (the real one runs `<file> version`).
pub fn put_in_place(dest: &Path, version: &str, body: &[u8], check: &dyn Fn(&Path) -> Result<String>) -> Result<()> {
    let releases = dest.join("releases");
    let incoming = releases.join(format!(".incoming-{}", version));
    let _ = std::fs::remove_dir_all(&incoming);
    std::fs::create_dir_all(&incoming)?;
    let file = incoming.join(exe_name());
    std::fs::write(&file, body).with_context(|| format!("cannot write {}", file.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755))?;
    }
    let said = match check(&file) {
        Ok(s) => s,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&incoming);
            bail!("the new version does not start on this computer ({}); nothing was changed", e);
        }
    };
    if !said.contains(&format!("v{} ", version)) {
        let _ = std::fs::remove_dir_all(&incoming);
        bail!("the downloaded program does not say it is v{} (it said: {}); nothing was changed", version, said.lines().next().unwrap_or("").trim());
    }
    let rel = releases.join(version);
    if rel.exists() {
        std::fs::rename(&rel, releases.join(format!(".replaced-{}-{}", version, crate::util::utc_stamp())))?;
    }
    std::fs::rename(&incoming, &rel)?;
    point_current_at(dest, version)?;
    prune(dest, version);
    Ok(())
}

/// Keep the current version and the `KEEP_OLD` newest others; older ones (and leftovers of earlier updates) go.
fn prune(dest: &Path, current: &str) {
    let releases = dest.join("releases");
    let mut old: Vec<String> = installed_versions(dest).into_iter().filter(|v| v != current).collect();
    old.sort_by_key(|v| std::cmp::Reverse(semver_key(v)));
    for v in old.into_iter().skip(KEEP_OLD) {
        let _ = std::fs::remove_dir_all(releases.join(v));
    }
    if let Ok(d) = std::fs::read_dir(&releases) {
        for e in d.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with(".incoming-") || n.starts_with(".write-test-") {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
    }
}

fn run_version(file: &Path) -> Result<String> {
    let out = std::process::Command::new(file).arg("version").stdin(std::process::Stdio::null()).output()
        .map_err(|e| anyhow!("{}", e))?;
    if !out.status.success() {
        bail!("it exited with {}", out.status);
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Download `rel`, check it and install it into `dest`. Returns the version now current.
pub async fn install(dest: &Path, rel: &Release) -> Result<String> {
    let inst = rel.installer.as_ref().with_context(|| format!("release {} has no installer for this system", rel.tag))?;
    let sums = rel.sums.as_ref().with_context(|| format!("release {} has no checksum file for this system", rel.tag))?;
    let sums_text = String::from_utf8_lossy(&download(sums).await?).into_owned();
    let want = checksum_for(&sums_text, &inst.name).with_context(|| format!("{} does not list {}", sums.name, inst.name))?;
    let body = download(inst).await?;
    let got = hex(&Sha256::digest(&body));
    if got != want {
        bail!("the download of {} is damaged or not the published file (checksum {} instead of {}); nothing was changed", inst.name, got, want);
    }
    let (dest, version) = (dest.to_path_buf(), rel.version.clone());
    tokio::task::spawn_blocking(move || put_in_place(&dest, &version, &body, &run_version)).await??;
    Ok(rel.version.clone())
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

// ------------------------------------------------------------------------------------------ status for the panel

#[derive(Serialize, Clone, Default)]
pub struct Status {
    pub current: String,
    /// Unix time of the last check that got an answer, and its result.
    pub checked_at: Option<f64>,
    pub latest: Option<Release>,
    pub newer: bool,
    pub error: Option<String>,
    /// "checking" or "installing" while that runs.
    pub busy: Option<String>,
    /// A version that was installed and is waiting for the restart.
    pub installed: Option<String>,
    /// A found update waits for these broadcasts to end before it is installed by itself.
    pub waiting_for_broadcasts: bool,
}

fn status_cell() -> &'static Mutex<Status> {
    static S: OnceLock<Mutex<Status>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Status { current: VERSION.to_string(), ..Default::default() }))
}

pub fn status() -> Status {
    status_cell().lock().unwrap().clone()
}

fn set(f: impl FnOnce(&mut Status)) {
    f(&mut status_cell().lock().unwrap());
}

/// Check now; updates the status. Returns the release found.
pub async fn check_now() -> Result<Release> {
    set(|s| s.busy = Some("checking".into()));
    let r = latest().await;
    set(|s| {
        s.busy = None;
        match &r {
            Ok(rel) => {
                s.checked_at = Some(crate::urt::now());
                s.newer = is_newer(&rel.version, VERSION);
                s.latest = Some(rel.clone());
                s.error = None;
            }
            Err(e) => s.error = Some(e.to_string()),
        }
    });
    r
}

/// Install the newest release and restart into it. Refused while a check or an install is running.
pub async fn install_now(app: &Arc<App>) -> Result<String> {
    {
        let mut s = status_cell().lock().unwrap();
        if s.busy.is_some() {
            bail!("an update check or install is already running");
        }
        if let Some(v) = &s.installed {
            bail!("v{} is already installed; restart the bot to start it", v);
        }
        s.busy = Some("installing".into());
    }
    let mut dir = None;
    let result = async {
        let dest = install_dir().map_err(|e| anyhow!(e))?;
        dir = Some(dest.clone());
        let rel = match status().latest {
            Some(r) => r,
            None => latest().await?,
        };
        if !is_newer(&rel.version, VERSION) {
            bail!("v{} is the newest version", VERSION);
        }
        tracing::info!("update: installing v{} (from v{}) ...", rel.version, VERSION);
        install(&dest, &rel).await
    }.await;
    set(|s| {
        s.busy = None;
        match &result {
            Ok(v) => { s.installed = Some(v.clone()); s.error = None; }
            Err(e) => s.error = Some(e.to_string()),
        }
    });
    match &result {
        Ok(v) => {
            tracing::info!("update: v{} is installed; restarting into it (`forge-gtv rollback` goes back to v{})", v, VERSION);
            let app = app.clone();
            // started by hand (no service), the new copy must be started from `current`: the running file is the old one
            let next = dir.map(|d| d.join("current").join(exe_name()));
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(1500)).await;
                app.stop_all().await;
                crate::admin::restart_process_into(next);
            });
        }
        Err(e) => tracing::warn!("update: not installed: {}", e),
    }
    result
}

/// The background job: check at start-up and every few hours; install by itself when that is switched on, this copy
/// can update itself, and no broadcast is running (they would end with the restart and are not started again).
pub async fn background(app: Arc<App>, mut stop: crate::util::StopRx) {
    let mut wait = FIRST_CHECK;
    let mut noted_found: Option<String> = None;
    while !stop.sleep_secs(wait).await {
        wait = CHECK_EVERY;
        let settings = load_settings(&app.cfg().data_dir);
        if !settings.auto_check {
            continue;
        }
        let rel = match check_now().await {
            Ok(r) => r,
            Err(e) => {
                tracing::info!("update check: {}", e);
                continue;
            }
        };
        if !is_newer(&rel.version, VERSION) || status().installed.is_some() {
            continue;
        }
        if noted_found.as_deref() != Some(rel.version.as_str()) {
            noted_found = Some(rel.version.clone());
            tracing::info!("update: v{} is available (this is v{}) - {}", rel.version, VERSION, rel.page);
        }
        if !settings.auto_install || install_dir().is_err() {
            continue;
        }
        let busy = !app.broadcasts().is_empty();
        set(|s| s.waiting_for_broadcasts = busy);
        if busy {
            wait = BUSY_RETRY;
            continue;
        }
        if install_now(&app).await.is_err() {
            wait = BUSY_RETRY.max(3600.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("gtv-upd-{}-{}", tag, crate::config::random_token(4)));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn versions_compare_by_number_not_by_text() {
        assert!(is_newer("3.9.10", "3.9.9"));
        assert!(is_newer("3.10.0", "3.9.6"));
        assert!(!is_newer("3.9.6", "3.9.6"));
        assert!(!is_newer("3.9.5", "3.9.6"));
    }

    #[test]
    fn the_release_answer_is_read_with_this_systems_files() {
        let (inst, sums) = asset_names("3.9.7").unwrap_or(("none".into(), "none".into()));
        let j = serde_json::json!({
            "tag_name": "v3.9.7", "html_url": "https://github.com/Aciddrop75/Forge-GTV/releases/tag/v3.9.7",
            "published_at": "2026-12-24T00:00:00Z", "body": "notes",
            "assets": [
                {"name": inst, "browser_download_url": format!("{}v3.9.7/{}", DOWNLOAD_PREFIX, inst), "size": 30_000_000},
                {"name": sums, "browser_download_url": format!("{}v3.9.7/{}", DOWNLOAD_PREFIX, sums), "size": 120},
                {"name": "LICENSE", "browser_download_url": "x", "size": 1}
            ]
        });
        let r = parse_release(&j).unwrap();
        assert_eq!((r.version.as_str(), r.tag.as_str()), ("3.9.7", "v3.9.7"));
        if asset_names("3.9.7").is_some() {
            assert_eq!(r.installer.unwrap().name, inst);
            assert_eq!(r.sums.unwrap().name, sums);
        }
        assert!(parse_release(&serde_json::json!({"tag_name": "nightly"})).is_err());
        assert_eq!(parse_release(&serde_json::json!({"tag_name": "v1.0.0", "html_url": "javascript:alert(1)"})).unwrap().page, "");
        assert!(parse_release(&serde_json::json!({})).is_err());
    }

    #[test]
    fn the_checksum_is_found_for_exactly_the_named_file() {
        let a = "a".repeat(64);
        let b = "B".repeat(64);
        let sums = format!("{}  forge-gtv-setup-3.9.7-linux-x86_64\n{} *other-file\nnot a line\n", a, b);
        assert_eq!(checksum_for(&sums, "forge-gtv-setup-3.9.7-linux-x86_64"), Some(a));
        assert_eq!(checksum_for(&sums, "other-file"), Some("b".repeat(64)));
        assert_eq!(checksum_for(&sums, "forge-gtv-setup-3.9.7-linux"), None);
        assert_eq!(checksum_for("abc  short\n", "short"), None);
    }

    #[tokio::test]
    async fn only_this_repositorys_release_files_are_downloaded() {
        let a = Asset { name: "x".into(), url: "https://example.com/forge-gtv".into(), size: 1 };
        assert!(download(&a).await.unwrap_err().to_string().contains("not a release file"));
        let big = Asset { name: "x".into(), url: format!("{}v1/x", DOWNLOAD_PREFIX), size: (MAX_DOWNLOAD + 1) as u64 };
        assert!(download(&big).await.unwrap_err().to_string().contains("too big"));
    }

    #[test]
    fn settings_default_to_on_and_live_outside_the_config() {
        let d = tmp("set");
        let ds = d.to_string_lossy().into_owned();
        assert_eq!(load_settings(&ds), Settings { auto_check: true, auto_install: true });
        save_settings(&ds, &Settings { auto_check: true, auto_install: false }).unwrap();
        assert!(!load_settings(&ds).auto_install);
        let _ = std::fs::remove_dir_all(d);
    }

    #[cfg(unix)]
    fn layout(d: &Path, version: &str) -> PathBuf {
        std::fs::create_dir_all(d.join("releases").join(version)).unwrap();
        std::fs::create_dir_all(d.join("shared")).unwrap();
        std::fs::write(d.join("shared/config.json"), "{}").unwrap();
        std::fs::write(d.join("releases").join(version).join("forge-gtv"), "old").unwrap();
        point_current_at(d, version).unwrap();
        d.join("releases").join(version).join("forge-gtv")
    }

    #[cfg(unix)]
    #[test]
    fn an_installed_copy_finds_its_folder_and_others_are_told_what_to_do() {
        let d = tmp("dir");
        let exe = layout(&d, "3.9.6");
        assert_eq!(install_dir_of(&exe).unwrap(), d);
        assert!(install_dir_of(&d.join("forge-gtv-standalone")).unwrap_err().contains("not set up with the installer"));
        let _ = std::fs::remove_dir_all(d);
    }

    #[cfg(unix)]
    #[test]
    fn a_checked_download_becomes_current_and_a_bad_one_changes_nothing() {
        let d = tmp("put");
        layout(&d, "3.9.6");
        let says = |v: &'static str| move |_: &Path| -> Result<String> { Ok(format!("The Forge GTV v{} (released x, Rust) - owner: y\n", v)) };
        // a file that does not start, or is another version: nothing changes
        assert!(put_in_place(&d, "3.9.7", b"new", &|_| Err(anyhow!("exec format error"))).is_err());
        assert!(put_in_place(&d, "3.9.7", b"new", &says("3.9.8")).unwrap_err().to_string().contains("does not say it is v3.9.7"));
        assert_eq!(crate::install::current_version(&d).as_deref(), Some("3.9.6"));
        assert!(!d.join("releases/3.9.7").exists() && !d.join("releases/.incoming-3.9.7").exists());
        // the real thing
        put_in_place(&d, "3.9.7", b"new", &says("3.9.7")).unwrap();
        assert_eq!(crate::install::current_version(&d).as_deref(), Some("3.9.7"));
        assert_eq!(std::fs::read(d.join("releases/3.9.7/forge-gtv")).unwrap(), b"new");
        assert!(d.join("releases/3.9.6/forge-gtv").exists(), "the old version stays for rollback");
        assert_eq!(std::fs::read_to_string(d.join("shared/config.json")).unwrap(), "{}");
        let _ = std::fs::remove_dir_all(d);
    }

    #[cfg(unix)]
    #[test]
    fn only_a_few_old_versions_are_kept() {
        let d = tmp("prune");
        for v in ["3.9.1", "3.9.2", "3.9.3", "3.9.4", "3.9.5"] {
            std::fs::create_dir_all(d.join("releases").join(v)).unwrap();
        }
        prune(&d, "3.9.5");
        assert_eq!(installed_versions(&d), vec!["3.9.2", "3.9.3", "3.9.4", "3.9.5"]);
        let _ = std::fs::remove_dir_all(d);
    }
}
