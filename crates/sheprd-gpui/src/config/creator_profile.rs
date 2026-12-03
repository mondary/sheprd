//! Portable appearance settings for the experimental PK creator profile.
use super::{Config, Daemon, Error, LOCAL_CONFIG, files::write_config};
use crate::Result;
use std::{fs, io::ErrorKind, path::Path};

impl Config {
    /// Apply the PK appearance in a single locked write, keeping unrelated settings.
    pub(crate) fn apply_pk_profile() -> Result<()> {
        let (_lock, local) = Self::prepare_files(&Self::path()?)?;
        Self::apply_pk_profile_path(&local)
    }

    pub(super) fn apply_pk_profile_path(path: &Path) -> Result<()> {
        let result = (|| -> Result<()> {
            let text = match fs::read_to_string(path) {
                Ok(text) => text,
                Err(error) if error.kind() == ErrorKind::NotFound => LOCAL_CONFIG.into(),
                Err(error) => return Err(error.into()),
            };
            let mut doc = text.parse::<toml_edit::DocumentMut>()?;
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
            write_config(path, &text)
        })();
        result.map_err(|error| error.at_path(path))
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
            "theme = 'Nord'\n[terminal]\nfamily = 'Monaco'\n[features]\nqa_menu = true\n",
        )?;
        Config::apply_pk_profile_path(&path)?;
        let saved = fs::read_to_string(path)?;
        let config = Config::parse_over(&saved, &Daemon::default())?;
        assert_eq!(config.theme, "PK");
        assert_eq!(config.status_icons, crate::config::StatusIcons::Orca);
        assert_eq!(config.terminal.size, 11.0);
        assert_eq!(config.terminal.family, "Monaco");
        assert!(config.features.moonframe_window);
        assert!(config.features.qa_menu);
        Ok(())
    }

    #[test]
    fn invalid_table_does_not_partially_write_the_profile() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("config.toml");
        let original = "theme = 'Nord'\nfeatures = false\n";
        fs::write(&path, original)?;
        assert!(Config::apply_pk_profile_path(&path).is_err());
        assert_eq!(fs::read_to_string(path)?, original);
        Ok(())
    }
}
