//! The commands of the catalogue (`pulse::command::CATALOG`) in Polish.
use super::Lang;

/// The words and help of a command as the window shows them.
pub(super) fn command(l: Lang, name: &str, help: &'static str) -> (String, &'static str) {
    match polish(name).filter(|_| l.0) {
        Some((words, help)) => (words.to_owned(), help),
        None => (name.replace('_', " "), help),
    }
}

/// Every entry of the catalogue has its words here, also those the list cannot run.
pub(super) fn polish(name: &str) -> Option<(&'static str, &'static str)> {
    Some(match name {
        "select_next" => ("następny wiersz", "następny wiersz kolejki"),
        "select_prev" => ("poprzedni wiersz", "poprzedni wiersz kolejki"),
        "toggle_author_filter" => (
            "filtr: czeka na autora",
            "pokaż tylko rekordy, które czekają na autora",
        ),
        "toggle_ready_filter" => ("filtr: gotowe", "pokaż tylko gotowe rekordy"),
        "set_filter_text" => (
            "filtruj tekstem",
            "filtruj po identyfikatorze lub tytule; Enter na pełnym identyfikatorze wybiera rekord, także spoza kolejki",
        ),
        "set_revision" => (
            "wybierz rewizję",
            "wybierz oglądaną rewizję: HEAD, tag lub dowolną wpisaną, np. 9444f6d^",
        ),
        "capture" => ("zapisz wybór", "zamroź wybrany rekord w tej rewizji"),
        "reset_layout" => ("przywróć układ", "przywróć domyślny układ paneli"),
        "open_projects" => (
            "otwórz projekty",
            "okno projektów: wybierz, dodaj lub usuń projekty i foldery projektów (tylko okno)",
        ),
        "toggle_left" => (
            "lewy obszar",
            "ukryj lub pokaż lewy obszar (Rekordy) i przywróć go na miejsce (tylko okno)",
        ),
        "toggle_bottom" => (
            "dolny obszar",
            "ukryj lub pokaż dolny obszar (Kolejka, Historia) i przywróć go na miejsce (tylko okno)",
        ),
        "refresh" => (
            "odśwież",
            "odczytaj HEAD na nowo; do tego czasu okno pokazuje otwarty commit (tylko okno)",
        ),
        "focus_next_panel" => (
            "następny panel",
            "przejdź do następnego lub poprzedniego panelu (tylko okno)",
        ),
        "close_tab" => (
            "zamknij kartę",
            "zamknij aktywną kartę; Kolejki zamknąć nie można (tylko okno)",
        ),
        "close_picker" => (
            "zamknij okienko",
            "zamknij wybór rewizji lub pole filtra (tylko okno)",
        ),
        _ => return None,
    })
}
