//! Read-only session metadata for the focused folder. Runs on the Details
//! provider thread, never the UI thread; transcript bodies are not read.
use chrono::{DateTime, Local, Utc};
use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const LIMIT: usize = 100;
const REFRESH: Duration = Duration::from_secs(10);

#[derive(Clone, Default)]
pub(super) struct Reader {
    root: String,
    checked: Option<Instant>,
    data: Value,
    local_host: Option<String>,
    host_checked: bool,
}

impl Reader {
    pub(super) fn read(&mut self, root: &str) -> Value {
        if self.root == root && self.checked.is_some_and(|at| at.elapsed() < REFRESH) {
            return self.data.clone();
        }
        let mut rows = Vec::new();
        let mut unavailable = Vec::new();
        if let Some(path) = sheprd_traces::path() {
            if !self.host_checked {
                self.local_host = path
                    .parent()
                    .and_then(|state| sheprd_traces::Host::local(state).ok())
                    .map(|host| host.id);
                self.host_checked = true;
            }
            match sheprd_traces::Store::open_read_only(&path) {
                Ok(Some(store)) => {
                    let scoped = Path::new(root)
                        .canonicalize()
                        .unwrap_or_else(|_| PathBuf::from(root));
                    let sessions = match self.local_host.as_deref() {
                        Some(host) => store.sessions_in_folder(
                            host,
                            &scoped.to_string_lossy(),
                            sheprd_traces::MAX_LIMIT,
                        ),
                        None => store.sessions(None, sheprd_traces::MAX_LIMIT),
                    };
                    match sessions {
                        Ok(sessions) => {
                            for session in sessions {
                                if self.local_host.as_deref() != Some(&session.host_id)
                                    || session
                                        .cwd
                                        .as_deref()
                                        .is_none_or(|cwd| !in_folder(root, cwd))
                                {
                                    continue;
                                }
                                rows.push(record(
                                    session.id,
                                    session.title.unwrap_or(session.native_id),
                                    session.agent.name(),
                                    session.cwd.unwrap_or_default(),
                                    session.started_at,
                                    session.updated_at,
                                ));
                            }
                        }
                        Err(_) => unavailable.push("Traces"),
                    }
                }
                Ok(None) => {}
                Err(_) => unavailable.push("Traces"),
            }
        }
        if let Some(path) = opencode_path().filter(|path| path.is_file()) {
            match opencode(&path, root) {
                Ok(sessions) => rows.extend(sessions),
                Err(_) => unavailable.push("OpenCode"),
            }
        }
        rows.sort_by(|a, b| {
            b["updated_at"]
                .as_i64()
                .cmp(&a["updated_at"].as_i64())
                .then_with(|| a["id"].as_str().cmp(&b["id"].as_str()))
        });
        let total = rows.len();
        rows.truncate(LIMIT);
        self.data = json!({"rows": rows, "total": total, "unavailable": unavailable});
        self.root = root.to_owned();
        self.checked = Some(Instant::now());
        self.data.clone()
    }
}

fn opencode_path() -> Option<PathBuf> {
    let data = sheprd_client::local_var("XDG_DATA_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| sheprd_client::local_path::home_dir().map(|home| home.join(".local/share")))?;
    Some(data.join("opencode/opencode.db"))
}

fn in_folder(root: &str, cwd: &str) -> bool {
    if !Path::new(cwd).is_absolute() {
        return false;
    }
    let root = Path::new(root)
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from(root));
    let cwd = Path::new(cwd)
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from(cwd));
    cwd.starts_with(root)
}

fn date(time: Option<i64>) -> Option<String> {
    time.and_then(DateTime::<Utc>::from_timestamp_millis)
        .map(|time| {
            time.with_timezone(&Local)
                .format("%Y-%m-%d %H:%M")
                .to_string()
        })
}

fn record(
    id: String,
    title: String,
    agent: &str,
    cwd: String,
    started: Option<i64>,
    updated: Option<i64>,
) -> Value {
    json!({
        "id": id, "title": title, "agent": agent, "folder": cwd,
        "started_at": started, "updated_at": updated.or(started),
        "created_date": date(started), "date": date(updated.or(started)),
    })
}

fn opencode(path: &Path, root: &str) -> rusqlite::Result<Vec<Value>> {
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    connection.busy_timeout(Duration::from_millis(100))?;
    // Bound paths, not a LIKE pattern: a '_' or '%' in a folder is literal.
    let canonical = Path::new(root)
        .canonicalize()
        .unwrap_or_else(|_| root.into());
    let original = root.trim_end_matches(std::path::MAIN_SEPARATOR);
    let canonical = canonical.to_string_lossy();
    let mut statement = connection.prepare(
        "SELECT id, title, directory, time_created, time_updated FROM session
         WHERE directory = ?1 OR directory = ?2
            OR substr(directory, 1, length(?1) + 1) = ?1 || '/'
            OR substr(directory, 1, length(?2) + 1) = ?2 || '/'
         ORDER BY time_updated DESC LIMIT 100",
    )?;
    let rows = statement.query_map([original, canonical.as_ref()], |row| {
        Ok(record(
            format!("opencode:{}", row.get::<_, String>(0)?),
            row.get(1)?,
            "opencode",
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
        ))
    })?;
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opencode_sessions_are_scoped_sorted_dated_and_read_only() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("opencode.db");
        let db = Connection::open(&path)?;
        db.execute_batch("CREATE TABLE session(id TEXT, title TEXT, directory TEXT, time_created INTEGER, time_updated INTEGER);")?;
        for (id, folder, time) in [
            ("old", "/project/app", 1_790_000_000_000_i64),
            ("new", "/project/app/sub", 1_790_000_100_000),
            ("other", "/project/apple", 1_790_000_200_000),
        ] {
            db.execute(
                "INSERT INTO session VALUES(?1, ?1, ?2, ?3, ?3)",
                rusqlite::params![id, folder, time],
            )?;
        }
        drop(db);
        let bytes = std::fs::read(&path)?;
        let rows = opencode(&path, "/project/app")?;
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["title"], "new");
        assert_eq!(rows[1]["title"], "old");
        assert!(
            rows[0]["date"]
                .as_str()
                .is_some_and(|date| date.len() == 16)
        );
        assert_eq!(std::fs::read(&path)?, bytes);
        assert!(!in_folder("/project/app", "/project/apple"));
        assert!(opencode(&path, "/project/absent")?.is_empty());
        Ok(())
    }
}
