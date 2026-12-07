//! The official Sheprd app beside the PK build: its installed version and,
//! when it is running, the release its own update check last saw. The PK
//! window shows it next to the PK version, so the two versions stay apart
//! and a pending official update is visible without opening the other app.

use std::sync::{
    Mutex, OnceLock,
    atomic::{AtomicBool, Ordering},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Status {
    pub(crate) current: String,
    pub(crate) latest: Option<String>,
    pub(crate) state: Option<String>,
}

static STATUS: OnceLock<Mutex<Option<Status>>> = OnceLock::new();
static STARTED: AtomicBool = AtomicBool::new(false);

fn cache() -> &'static Mutex<Option<Status>> {
    STATUS.get_or_init(|| Mutex::new(None))
}

pub(crate) fn status() -> Option<Status> {
    cache().lock().ok().and_then(|status| status.clone())
}

/// Reads the official app once, off the UI thread: its bundle version at
/// once, then the version and update state its own check reports.
pub(crate) fn refresh() {
    #[cfg(target_os = "macos")]
    if !STARTED.swap(true, Ordering::Relaxed) {
        if let Some(current) = installed_version() {
            if let Ok(mut status) = cache().lock() {
                *status = Some(Status {
                    current,
                    latest: None,
                    state: None,
                });
            }
        }
        std::thread::Builder::new()
            .name("official-sheprd-version".into())
            .spawn(|| {
                let status = query();
                if let Ok(mut slot) = cache().lock() {
                    if status.is_some() {
                        *slot = status;
                    }
                }
            })
            .ok();
    }
}

#[cfg(target_os = "macos")]
fn official_bin() -> Option<std::path::PathBuf> {
    let mut candidates = vec![std::path::PathBuf::from(
        "/Applications/Sheprd.app/Contents/MacOS/sheprd",
    )];
    if let Some(home) = std::env::var_os("HOME") {
        candidates.push(
            std::path::PathBuf::from(home)
                .join("Applications/Sheprd.app/Contents/MacOS/sheprd"),
        );
    }
    candidates.into_iter().find(|path| path.is_file())
}

#[cfg(target_os = "macos")]
fn installed_version() -> Option<String> {
    let bin = official_bin()?;
    let plist = bin.parent()?.parent()?.join("Info.plist");
    let output = std::process::Command::new("/usr/bin/plutil")
        .args(["-extract", "CFBundleShortVersionString", "raw", "-o", "-"])
        .arg(plist)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let version = String::from_utf8(output.stdout).ok()?;
    let version = version.trim();
    (!version.is_empty()).then(|| version.to_owned())
}

#[cfg(target_os = "macos")]
fn query() -> Option<Status> {
    let bin = official_bin()?;
    let output = std::process::Command::new(&bin)
        .args(["update", "status", "--json"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    let current = json
        .get("current")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
        .or_else(installed_version)?;
    Some(Status {
        current,
        latest: json
            .get("latest")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned),
        state: json
            .get("state")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned),
    })
}

#[cfg(not(target_os = "macos"))]
fn query() -> Option<Status> {
    None
}
