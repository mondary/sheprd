//! Portable appearance settings for the experimental PK creator profile.
use super::{Config, Daemon, Error, LOCAL_CONFIG, files::write_config};
use crate::Result;
use std::{
    collections::BTreeMap,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

const ROOT_KEYS: &[&str] = &[
    "theme",
    "accent",
    "status_icons",
    "edge_rail",
    "show_agents",
    "show_agents_header",
    "show_sidebar_search",
    "show_repository_icons",
    "show_device_icons",
    "show_system_load",
    "show_sidebar_gpu_load",
    "show_gpu_load",
    "show_network_quality",
];
const TABLE_KEYS: &[(&str, &[&str])] = &[
    ("ui", &["size"]),
    (
        "sidebar",
        &["size", "activity_bar", "automations", "ports_count"],
    ),
    ("tabs", &["size"]),
    ("terminal", &["size"]),
    ("features", &["moonframe_window", "moonframe_tools"]),
    (
        "status_bar",
        &[
            "usage",
            "system_load",
            "gpu_detail",
            "theme",
            "shortcuts",
            "report_issue",
        ],
    ),
];

#[derive(serde::Serialize, serde::Deserialize)]
struct BeforeProfile {
    fields: BTreeMap<String, Option<String>>,
    details: crate::preferences::DetailsPosition,
}

fn backup_path(path: &Path) -> PathBuf {
    path.with_extension("pk-profile-backup.json")
}

fn field(doc: &toml_edit::DocumentMut, section: Option<&str>, key: &str) -> Option<String> {
    let item = match section {
        Some(section) => doc.get(section)?.as_table_like()?.get(key)?,
        None => doc.get(key)?,
    };
    item.as_value().map(ToString::to_string)
}

fn before_profile(
    doc: &toml_edit::DocumentMut,
    details: crate::preferences::DetailsPosition,
) -> BeforeProfile {
    let mut fields = BTreeMap::new();
    for &key in ROOT_KEYS {
        fields.insert(key.into(), field(doc, None, key));
    }
    let layout_table = doc
        .get("layout")
        .and_then(toml_edit::Item::as_table_like)
        .is_some();
    fields.insert(
        "layout".into(),
        if layout_table {
            field(doc, Some("layout"), "mode")
        } else {
            field(doc, None, "layout")
        },
    );
    for &(section, keys) in TABLE_KEYS {
        for &key in keys {
            fields.insert(format!("{section}.{key}"), field(doc, Some(section), key));
        }
    }
    BeforeProfile { fields, details }
}

fn restore_field(
    doc: &mut toml_edit::DocumentMut,
    path: &str,
    value: &Option<String>,
) -> Result<()> {
    let parsed = if let Some(value) = value {
        let mut document = format!("value = {value}").parse::<toml_edit::DocumentMut>()?;
        document.remove("value")
    } else {
        None
    };
    let (section, key) = path
        .split_once('.')
        .map_or((None, path), |(section, key)| (Some(section), key));
    if let Some(section) = section {
        if parsed.is_some() && doc.get(section).is_none() {
            doc[section] = toml_edit::Item::Table(toml_edit::Table::new());
        }
        if let Some(item) = doc.get_mut(section) {
            let table = item.as_table_like_mut().ok_or_else(|| Error::KeyNotTable {
                key: section.into(),
            })?;
            if let Some(parsed) = parsed {
                table.insert(key, parsed);
            } else {
                table.remove(key);
            }
        }
    } else if path == "layout"
        && doc
            .get("layout")
            .and_then(toml_edit::Item::as_table_like)
            .is_some()
    {
        if let Some(table) = doc
            .get_mut("layout")
            .and_then(toml_edit::Item::as_table_like_mut)
        {
            if let Some(parsed) = parsed {
                table.insert("mode", parsed);
            } else {
                table.remove("mode");
            }
        }
    } else if let Some(parsed) = parsed {
        doc[path] = parsed;
    } else {
        doc.remove(path);
    }
    Ok(())
}

impl Config {
    /// Apply the PK appearance in a single locked write, keeping unrelated settings.
    pub(crate) fn apply_pk_profile(details: crate::preferences::DetailsPosition) -> Result<()> {
        let (_lock, local) = Self::prepare_files(&Self::path()?)?;
        Self::apply_pk_profile_path(&local, details)
    }

    pub(super) fn apply_pk_profile_path(
        path: &Path,
        details: crate::preferences::DetailsPosition,
    ) -> Result<()> {
        let result = (|| -> Result<()> {
            let text = match fs::read_to_string(path) {
                Ok(text) => text,
                Err(error) if error.kind() == ErrorKind::NotFound => LOCAL_CONFIG.into(),
                Err(error) => return Err(error.into()),
            };
            let mut doc = text.parse::<toml_edit::DocumentMut>()?;
            let before = before_profile(&doc, details);
            doc["theme"] = toml_edit::value("PK");
            doc["accent"] = toml_edit::value("theme");
            if let Some(layout) = doc
                .get_mut("layout")
                .and_then(toml_edit::Item::as_table_like_mut)
            {
                layout.insert("mode", toml_edit::value("compact-rounded"));
            } else {
                doc["layout"] = toml_edit::value("compact-rounded");
            }
            doc["status_icons"] = toml_edit::value("orca");
            for (key, value) in [
                ("edge_rail", true),
                ("show_agents", false),
                ("show_agents_header", false),
                ("show_sidebar_search", true),
                ("show_repository_icons", true),
                ("show_device_icons", true),
                ("show_system_load", true),
                ("show_sidebar_gpu_load", true),
                ("show_gpu_load", true),
                ("show_network_quality", false),
            ] {
                doc[key] = toml_edit::value(value);
            }
            for name in ["ui", "sidebar", "tabs", "terminal"] {
                let table = doc
                    .entry(name)
                    .or_insert(toml_edit::Item::Table(toml_edit::Table::new()))
                    .as_table_like_mut()
                    .ok_or_else(|| Error::KeyNotTable { key: name.into() })?;
                table.insert("size", toml_edit::value(11.0));
            }
            let features = doc
                .entry("features")
                .or_insert(toml_edit::Item::Table(toml_edit::Table::new()))
                .as_table_like_mut()
                .ok_or_else(|| Error::KeyNotTable {
                    key: "features".into(),
                })?;
            features.insert("moonframe_window", toml_edit::value(true));
            features.insert("moonframe_tools", toml_edit::value(true));
            let sidebar = doc["sidebar"]
                .as_table_like_mut()
                .ok_or_else(|| Error::KeyNotTable {
                    key: "sidebar".into(),
                })?;
            for key in ["activity_bar", "automations", "ports_count"] {
                sidebar.insert(key, toml_edit::value(true));
            }
            let status = doc
                .entry("status_bar")
                .or_insert(toml_edit::Item::Table(toml_edit::Table::new()))
                .as_table_like_mut()
                .ok_or_else(|| Error::KeyNotTable {
                    key: "status_bar".into(),
                })?;
            for key in ["usage", "system_load", "gpu_detail"] {
                status.insert(key, toml_edit::value("compact"));
            }
            for key in ["theme", "shortcuts", "report_issue"] {
                status.insert(key, toml_edit::value("hidden"));
            }
            let text = doc.to_string();
            Self::parse_over(&text, &Daemon::default())?;
            // The first application while no snapshot exists owns the
            // "previous" state. Re-applying an active profile must not
            // replace it with the profile's own values.
            let backup = backup_path(path);
            let valid = fs::read(&backup)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<BeforeProfile>(&bytes).ok());
            if valid.is_none() {
                write_config(&backup, &serde_json::to_string(&before)?)?;
            }
            write_config(path, &text)
        })();
        result.map_err(|error| error.at_path(path))
    }

    pub(crate) fn restore_pk_profile() -> Result<crate::preferences::DetailsPosition> {
        let (_lock, local) = Self::prepare_files(&Self::path()?)?;
        Self::restore_pk_profile_path(&local)
    }

    fn restore_pk_profile_path(path: &Path) -> Result<crate::preferences::DetailsPosition> {
        let backup = backup_path(path);
        let saved: BeforeProfile = serde_json::from_slice(&fs::read(&backup)?)?;
        let mut doc = fs::read_to_string(path)?.parse::<toml_edit::DocumentMut>()?;
        for (key, value) in &saved.fields {
            restore_field(&mut doc, key, value)?;
        }
        let text = doc.to_string();
        Self::parse_over(&text, &Daemon::default())?;
        write_config(path, &text)?;
        // The snapshot ends with the profile: the next Apply records the
        // then-current settings as the new "previous" state.
        fs::remove_file(backup)?;
        Ok(saved.details)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_preserves_unrelated_preferences() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("config.toml");
        fs::write(
            &path,
            // i18n: data
            "theme = 'Nord'\n[terminal]\nfamily = 'Monaco'\n[features]\nqa_menu = true\n",
        )?;
        Config::apply_pk_profile_path(&path, crate::preferences::DetailsPosition::Hidden)?;
        let saved = fs::read_to_string(&path)?;
        let config = Config::parse_over(&saved, &Daemon::default())?;
        assert_eq!(config.theme, "PK");
        assert_eq!(config.status_icons, crate::config::StatusIcons::Orca);
        assert_eq!(config.terminal.size, 11.0);
        assert_eq!(config.terminal.family, "Monaco");
        assert!(config.features.moonframe_window);
        assert!(config.features.qa_menu);
        // Applying twice must keep the original snapshot; unrelated edits made
        // while PK is active must survive restoration.
        Config::apply_pk_profile_path(&path, crate::preferences::DetailsPosition::Right)?;
        let edited = fs::read_to_string(&path)?.replace("qa_menu = true", "qa_menu = false");
        fs::write(&path, edited)?;
        assert_eq!(
            Config::restore_pk_profile_path(&path)?,
            crate::preferences::DetailsPosition::Hidden
        );
        let restored = fs::read_to_string(&path)?;
        assert_eq!(
            Config::parse_over(&restored, &Daemon::default())?.theme,
            "Nord"
        );
        assert!(restored.contains("qa_menu = false"));
        // After a restore, the next Apply snapshots the then-current state.
        let mut doc = restored.parse::<toml_edit::DocumentMut>()?;
        doc["theme"] = toml_edit::value("monocode");
        fs::write(&path, doc.to_string())?;
        Config::apply_pk_profile_path(&path, crate::preferences::DetailsPosition::Left)?;
        Config::restore_pk_profile_path(&path)?;
        assert_eq!(
            Config::parse_over(&fs::read_to_string(&path)?, &Daemon::default())?.theme,
            "monocode"
        );
        Ok(())
    }

    #[test]
    fn a_second_apply_keeps_the_original_snapshot() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("config.toml");
        fs::write(&path, "theme = 'monocode'\n")?;
        Config::apply_pk_profile_path(&path, crate::preferences::DetailsPosition::Right)?;
        // The user switches to a light theme while PK stays applied, then
        // presses Apply again: the snapshot must still hold monocode.
        // i18n: data
        fs::write(&path, "theme = 'Catppuccin Latte'\n")?;
        Config::apply_pk_profile_path(&path, crate::preferences::DetailsPosition::Right)?;
        Config::restore_pk_profile_path(&path)?;
        assert_eq!(
            Config::parse_over(&fs::read_to_string(&path)?, &Daemon::default())?.theme,
            "monocode"
        );
        Ok(())
    }

    #[test]
    fn invalid_table_does_not_partially_write_the_profile() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("config.toml");
        // i18n: data
        let original = "theme = 'Nord'\nfeatures = false\n";
        fs::write(&path, original)?;
        assert!(
            Config::apply_pk_profile_path(&path, crate::preferences::DetailsPosition::Right)
                .is_err()
        );
        assert_eq!(fs::read_to_string(path)?, original);
        Ok(())
    }
}
