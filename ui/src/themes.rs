//! The themes built into the program, in a release build as in any other. The window's setting
//! picks one of them; `theme` holds the one that is drawn.
use crate::theme::{self, Theme};
use crate::{devtool, PulseApp};

/// One theme of the program.
pub struct BuiltIn {
    /// What the state file holds.
    pub id: &'static str,
    pub en: &'static str,
    pub pl: &'static str,
    /// The tokens that differ from `Theme::default()`; `None` is that theme itself.
    json: Option<&'static str>,
}

/// The first one is the look of the program.
pub static BUILT_IN: [BuiltIn; 2] = [
    BuiltIn {
        id: "readable",
        en: "Readable",
        pl: "Czytelny",
        json: Some(include_str!("../themes/readable.json")),
    },
    BuiltIn {
        id: "violet",
        en: "Violet",
        pl: "Fioletowy",
        json: None,
    },
];

/// The theme of `id`; an unknown or an empty one means the first.
pub fn find(id: &str) -> &'static BuiltIn {
    let known = BUILT_IN.iter().find(|built_in| built_in.id == id);
    known.unwrap_or(&BUILT_IN[0])
}

impl BuiltIn {
    pub fn theme(&self) -> Theme {
        // The files are part of the program and a test reads each of them.
        let read = self.json.and_then(|json| Theme::from_json(json).ok());
        read.unwrap_or_default()
    }

    /// Draws every window in this theme from its next frame on.
    pub(crate) fn show(&self) {
        theme::set(self.theme());
    }
}

impl PulseApp {
    /// The id of the theme the person chose.
    pub fn chosen_theme(&self) -> &'static str {
        find(self.model.solution.theme_id()).id
    }

    /// For the start of the program, after the state is read: the chosen theme, and over it
    /// `ui/theme.json` in a debug build that has one. Not part of `new`, so that a test which
    /// builds a window does not change the theme of the others. The error is the file's.
    pub fn start_theme(&mut self) -> Result<(), String> {
        find(self.model.solution.theme_id()).show();
        let loaded = devtool::load_at_start();
        let file = loaded.is_ok() && devtool::enabled() && devtool::theme_path().is_file();
        self.model.solution.theme_comes_from_file(file);
        loaded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_built_in_theme_loads_and_is_named_in_both_languages() {
        for built_in in &BUILT_IN {
            if let Some(json) = built_in.json {
                Theme::from_json(json).unwrap_or_else(|e| panic!("{}: {e}", built_in.id));
            }
            assert!(!built_in.en.is_empty() && !built_in.pl.is_empty());
            assert_ne!(built_in.en, built_in.pl);
        }
        assert_eq!(find("violet").theme(), Theme::default());
        assert_ne!(find("readable").theme(), Theme::default());
    }

    #[test]
    fn an_unknown_or_missing_id_means_readable() {
        for id in ["", "neon", "Violet"] {
            assert_eq!(find(id).id, "readable", "{id:?}");
        }
        assert_eq!(find("violet").id, "violet");
    }
}
