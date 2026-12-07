//! The Settings row model: what one catalog entry points at, and when its
//! page offers it. Split from the catalog itself so the table can grow
//! without crossing the file-size limit.

use crate::{
    config::Feature,
    i18n,
    settings_window::{Section, ui},
};

pub(crate) struct Entry {
    pub section: Section,
    pub id: &'static str,
    /// The message naming the row.
    pub title: &'static str,
    /// The message describing it, or empty when it has none.
    pub description: &'static str,
    /// Which config file stores this setting (for Herdr/Sheprd scope filters).
    pub source: ui::Source,
    /// When the page renders this row; search offers it only then.
    pub availability: Availability,
}

/// The state a row needs to be rendered at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Availability {
    Always,
    /// Only while the drafted theme follows the system as a light/dark pair.
    FollowingSystemTheme,
    /// Only on platforms with launch-at-login support (Windows and Linux).
    LaunchAtLogin,
    /// Only while chats play message effects; Settings > Chat hides the
    /// rows that tune them otherwise.
    MessageEffects,
    /// Only while a cloud provider is turned on; Settings > Cloud devices
    /// shows nothing else otherwise.
    #[cfg(feature = "cloud")]
    CloudProviders,
}

impl Entry {
    pub(crate) fn title(&self) -> String {
        i18n::message(self.title, &[])
    }

    /// The description in the current locale, empty when the row has none.
    pub(crate) fn description(&self) -> String {
        if self.description.is_empty() {
            return String::new();
        }
        i18n::message(self.description, &[])
    }

    pub(super) const fn only(self, availability: Availability) -> Self {
        Self {
            availability,
            ..self
        }
    }

    pub(super) const fn herdr(self) -> Self {
        Self {
            source: ui::Source::Herdr,
            ..self
        }
    }
}

pub(super) const fn entry(
    section: Section,
    id: &'static str,
    title: &'static str,
    description: &'static str,
) -> Entry {
    Entry {
        section,
        id,
        title,
        description,
        source: ui::Source::Sheprd,
        availability: Availability::Always,
    }
}

/// A `[features]` flag's row: cloud toggles live in Cloud devices, other flags
/// live in Labs.
pub(super) const fn feature(feature: Feature) -> Entry {
    let section = if feature.is_cloud() {
        #[cfg(feature = "cloud")]
        {
            Section::CloudDevices
        }
        #[cfg(not(feature = "cloud"))]
        {
            Section::Labs
        }
    } else {
        Section::Labs
    };
    entry(
        section,
        feature.setting_id(),
        feature.message(),
        feature.description_message(),
    )
}
