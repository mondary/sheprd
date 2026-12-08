//! When each workspace was last brought to the front in this client, so
//! Spaces can show the sessions the user worked in during the day, even
//! after a restart and whether or not an agent changed state. Keyed by
//! endpoint, folder and label: workspace IDs can come back on another
//! workspace after a daemon restart.

use chrono::{Local, TimeZone};
use gpui::{App, Global};
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    collections::HashMap,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

const FILE: &str = "workspace-usage.json";
/// Days of stamps kept. Only today's is shown; a few more survive a timezone
/// change or a session left open past midnight.
const KEEP_MS: u64 = 8 * 24 * 60 * 60 * 1000;
const MAX_ENTRIES: usize = 512;
const MAX_KEY_BYTES: usize = 4096;
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;
/// A workspace left focused is stamped again at most this often.
const TOUCH_EVERY_MS: u64 = 60 * 1000;

#[derive(Serialize, Deserialize, Default)]
struct Saved {
    used: HashMap<String, u64>,
}

pub(crate) struct WorkspaceUsage {
    used: RefCell<HashMap<String, u64>>,
    writer: Option<crate::state_file::Writer<Saved>>,
    quitting: bool,
}

impl Global for WorkspaceUsage {}

impl Default for WorkspaceUsage {
    fn default() -> Self {
        Self {
            used: RefCell::new(HashMap::new()),
            writer: None,
            quitting: false,
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or(0)
}

/// The local day's first millisecond. DST can make midnight ambiguous; the
/// earliest reading is still inside today.
fn local_midnight_ms() -> u64 {
    let now = Local::now();
    now.date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|midnight| Local.from_local_datetime(&midnight).earliest())
        .map_or_else(
            || now.timestamp_millis().max(0) as u64,
            |midnight| midnight.timestamp_millis().max(0) as u64,
        )
}

impl WorkspaceUsage {
    fn path() -> Option<PathBuf> {
        crate::preferences::state_dir().map(|dir| dir.join(FILE))
    }

    /// Reads the stamps saved by the last run. A missing or damaged file
    /// starts empty; old and oversized entries are forgotten.
    pub(crate) fn load() -> Self {
        let path = Self::path();
        let now = now_ms();
        let mut used: HashMap<String, u64> = path
            .as_deref()
            .map(|path| {
                crate::state_file::read(path, MAX_FILE_BYTES).and_then(|bytes| {
                    bytes.as_deref().map_or(Ok(HashMap::new()), |bytes| {
                        let saved: Saved = serde_json::from_slice(bytes)?;
                        Ok(saved.used)
                    })
                })
            })
            .transpose()
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "Cannot restore workspace usage");
                None
            })
            .unwrap_or_default();
        used.retain(|key, at| {
            key.len() <= MAX_KEY_BYTES && *at <= now && now.saturating_sub(*at) <= KEEP_MS
        });
        if used.len() > MAX_ENTRIES {
            let mut newest: Vec<_> = used.into_iter().collect();
            newest.sort_unstable_by_key(|(_, at)| std::cmp::Reverse(*at));
            newest.truncate(MAX_ENTRIES);
            used = newest.into_iter().collect();
        }
        let writer =
            path.and_then(
                |path| match crate::state_file::Writer::start("workspace-usage", path) {
                    Ok(writer) => Some(writer),
                    Err(error) => {
                        tracing::warn!(%error, "Cannot start the workspace usage worker");
                        None
                    }
                },
            );
        Self {
            used: RefCell::new(used),
            writer,
            quitting: false,
        }
    }

    pub(crate) fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.on_app_quit(|cx| {
            let usage = cx.global_mut::<Self>();
            usage.quitting = true;
            let writer = usage.writer.take();
            cx.background_executor().spawn(async move {
                if let Some(writer) = writer {
                    writer.finish();
                }
            })
        })
        .detach();
    }

    pub(crate) fn of(cx: &App) -> Option<&Self> {
        cx.try_global::<Self>()
    }

    /// A workspace's identity across daemon restarts: its host, checkout,
    /// and the label the user gave it.
    pub(crate) fn key(endpoint: &str, folder: &str, label: &str) -> String {
        format!("{endpoint}\0{folder}\0{label}")
    }

    /// Stamps a workspace now, unless it was stamped less than a minute ago.
    pub(crate) fn touch(&self, key: &str) {
        self.touch_at(key, now_ms());
    }

    fn touch_at(&self, key: &str, at: u64) {
        if key.len() > MAX_KEY_BYTES || self.quitting {
            return;
        }
        {
            let mut used = self.used.borrow_mut();
            if used
                .get(key)
                .is_some_and(|stamped| at.saturating_sub(*stamped) < TOUCH_EVERY_MS)
            {
                return;
            }
            used.insert(key.to_owned(), at);
        }
        self.save();
    }

    /// Whether the workspace was used since local midnight.
    pub(crate) fn used_today(&self, key: &str) -> bool {
        self.used_since(key, local_midnight_ms())
    }

    fn used_since(&self, key: &str, since: u64) -> bool {
        self.used.borrow().get(key).is_some_and(|at| *at >= since)
    }

    fn save(&self) {
        if self.quitting {
            return;
        }
        if let Some(writer) = &self.writer {
            writer.save(Saved {
                used: self.used.borrow().clone(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage(entries: &[(&str, u64)]) -> WorkspaceUsage {
        WorkspaceUsage {
            used: RefCell::new(
                entries
                    .iter()
                    .map(|(key, at)| ((*key).to_owned(), *at))
                    .collect(),
            ),
            writer: None,
            quitting: false,
        }
    }

    #[test]
    fn a_stamp_is_throttled_but_refreshes_later() {
        let usage = usage(&[]);
        let key = WorkspaceUsage::key("local", "/project", "Project");
        usage.touch_at(&key, 10_000);
        assert!(usage.used_since(&key, 10_000));
        usage.touch_at(&key, 20_000);
        assert!(!usage.used_since(&key, 15_000), "a second touch waited");
        usage.touch_at(&key, 10_000 + TOUCH_EVERY_MS + 1);
        assert!(usage.used_since(&key, 10_000 + TOUCH_EVERY_MS + 1));
    }

    #[test]
    fn a_workspace_used_before_midnight_is_not_today() {
        let key = WorkspaceUsage::key("ssh:host", "/remote/project", "Remote");
        let usage = usage(&[(key.as_str(), 1_000)]);
        assert!(!usage.used_since(&key, 2_000));
        assert!(usage.used_since(&key, 1_000));
    }

    #[test]
    fn the_key_keeps_the_host_folder_and_label_apart() {
        assert_ne!(
            WorkspaceUsage::key("local", "/project", "Project"),
            WorkspaceUsage::key("local", "/project", "Other")
        );
        assert_ne!(
            WorkspaceUsage::key("local", "/project", "Project"),
            WorkspaceUsage::key("ssh:host", "/project", "Project")
        );
    }
}
