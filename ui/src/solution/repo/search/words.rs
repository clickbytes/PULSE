//! The commands of the catalogue (`pulse::command::CATALOG`): their names in Polish. What a
//! command does is said in the words of the list of keys (F1), in both languages.
use super::super::keys::help;
use super::Lang;
use pulse::command::CATALOG;

/// The words and help of a command as the window shows them.
pub(super) fn command(l: Lang, name: &str) -> (String, &'static str) {
    let words = match polish_name(name).filter(|_| l.0) {
        Some(words) => words.to_owned(),
        None => name.replace('_', " "),
    };
    (words, help_of(l, name))
}

/// What a command is also found by in a Polish window.
pub(super) fn polish(name: &str) -> Option<(&'static str, &'static str)> {
    Some((polish_name(name)?, help_of(Lang(true), name)))
}

fn help_of(l: Lang, name: &str) -> &'static str {
    let command = CATALOG.iter().find(|c| c.name == name);
    command.map_or("", |c| help(l, c))
}

/// Every entry of the catalogue has its name here, also those the list cannot run.
fn polish_name(name: &str) -> Option<&'static str> {
    Some(match name {
        "select_next" => "następny wiersz",
        "select_prev" => "poprzedni wiersz",
        "toggle_author_filter" => "filtr: czeka na autora",
        "toggle_ready_filter" => "filtr: gotowe",
        "set_filter_text" => "filtruj tekstem",
        "set_revision" => "wybierz rewizję",
        "capture" => "zapisz wybór",
        "reset_layout" => "przywróć układ",
        "open_projects" => "otwórz projekty",
        "toggle_left" => "lewy obszar",
        "toggle_bottom" => "dolny obszar",
        "refresh" => "odśwież",
        "focus_next_panel" => "następny panel",
        "close_tab" => "zamknij kartę",
        "close_picker" => "zamknij okienko",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_of_the_catalogue_has_polish_words() {
        for c in CATALOG {
            let Some((name, help)) = polish(c.name) else {
                panic!("no Polish words: {}", c.name);
            };
            assert!(!name.is_empty() && help != c.help, "{}", c.name);
        }
    }

    #[test]
    fn a_region_is_called_as_the_list_of_keys_calls_it() {
        let (_, left) = command(Lang(false), "toggle_left");
        let (_, bottom) = command(Lang(false), "toggle_bottom");
        assert!(left.contains("(Records)"), "{left}");
        assert!(bottom.contains("(Queue and History)"), "{bottom}");
    }
}
