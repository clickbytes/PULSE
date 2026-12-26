use super::*;
use pulse::solution::data_schema::DeclaredData;

pub(super) fn show(ui: &mut Ui, l: Lang, w: &SolutionView, key: &str) -> bool {
    let Some(data) = w.view.declared_data.get(key) else {
        return false;
    };
    ui.push_id(("declared-data", key), |ui| {
        crate::widgets::record_title(ui, &data.title);
        ui.label(key);
        card(
            ui,
            l.t("Declared data schema", "Zadeklarowany schemat danych"),
            |ui| {
                ui.label(shape_words(l, &data.shape.kind));
                let range = widgets::page_with_labels(
                    ui,
                    "fields",
                    data.fields.len(),
                    l.t("Previous columns", "Poprzednie kolumny"),
                    l.t("Next columns", "Następne kolumny"),
                );
                columns(ui, l, data, range);
            },
        );
        diagnostics(ui, l, data);
        table(ui, l, data);
        card(ui, l.t("Pinned sources", "Przypięte źródła"), |ui| {
            if let Some((repo, path)) = key.split_once('/') {
                ui.label(format!("{repo} / {}", data.descriptor_path));
                if let Some(version) = w.receipt.versions.get(repo) {
                    identifier(
                        ui,
                        l.t("Source revision", "Wersja źródła"),
                        &version.revision,
                    );
                    if let Some(stamp) = version.files.get(&data.descriptor_path) {
                        identifier(ui, l.t("Descriptor stamp", "Skrót opisu"), &stamp.hash);
                    }
                    if path != data.descriptor_path {
                        if let Some(stamp) = version.files.get(path) {
                            identifier(ui, l.t("Data stamp", "Skrót danych"), &stamp.hash);
                        }
                    }
                }
            }
        });
    });
    true
}

/// The shape of the description in words.
pub(super) fn shape_words(l: Lang, kind: &str) -> String {
    match kind {
        "series" => l.t("Points along one axis", "Punkty wzdłuż jednej osi"),
        "grid" => l.t("A grid of values", "Siatka wartości"),
        "values" => l.t("A list of values", "Lista wartości"),
        "table" => l.t("A table", "Tabela"),
        other => return format!("{} · {other}", l.t("Shape", "Kształt")),
    }
    .to_owned()
}

/// What the description says about each column, one row each, under named heads.
fn columns(ui: &mut Ui, l: Lang, data: &DeclaredData, range: std::ops::Range<usize>) {
    // The stripes reach as far as the rule over the table.
    let right = ui.available_rect_before_wrap().right();
    egui::ScrollArea::horizontal()
        .id_salt("columns-scroll")
        .show(ui, |ui| {
            egui::Grid::new("columns").striped(true).show(ui, |ui| {
                for head in [
                    l.t("Column", "Kolumna"),
                    l.t("What it is", "Co to jest"),
                    l.t("Kind of value", "Rodzaj wartości"),
                    l.t("Unit", "Jednostka"),
                ] {
                    ui.weak(head);
                }
                // The last column takes what is left of the width.
                let rest = (right - ui.cursor().left()).max(0.0).floor();
                ui.horizontal(|ui| {
                    ui.set_min_width(rest);
                    ui.weak(l.t("May be empty", "Może być puste"));
                });
                ui.end_row();
                for field in &data.fields[range] {
                    ui.strong(&field.name);
                    let role = role_words(l, data, &field.name);
                    let what: Vec<&str> = field.title.as_deref().into_iter().chain(role).collect();
                    ui.label(if what.is_empty() {
                        "–".to_owned()
                    } else {
                        what.join(", ")
                    });
                    ui.label(kind_words(l, &field.kind));
                    ui.label(match field.unit.as_deref() {
                        // The description writes 1 for a number that has no unit.
                        Some("1") => l.t("plain number", "sama liczba"),
                        Some(unit) => unit,
                        None => l.t("not written", "nie zapisano"),
                    });
                    ui.label(if field.required() {
                        l.t("no", "nie")
                    } else {
                        l.t("yes", "tak")
                    });
                    ui.end_row();
                }
            });
        });
}

/// What the shape of the description uses a column for.
fn role_words(l: Lang, data: &DeclaredData, name: &str) -> Option<&'static str> {
    let shape = &data.shape;
    let is = |column: &Option<String>| column.as_deref() == Some(name);
    if is(&shape.x) {
        Some(l.t("horizontal axis", "oś pozioma"))
    } else if shape.y.iter().any(|column| column == name) {
        Some(l.t("vertical axis", "oś pionowa"))
    } else if is(&shape.group) {
        Some(l.t("groups the points", "grupuje punkty"))
    } else if is(&shape.value) {
        Some(l.t("the measured value", "mierzona wartość"))
    } else if is(&shape.uncertainty) {
        Some(l.t("uncertainty of the value", "niepewność wartości"))
    } else {
        None
    }
}

fn kind_words<'a>(l: Lang, kind: &'a str) -> &'a str {
    match kind {
        "string" => l.t("text", "tekst"),
        "number" => l.t("number", "liczba"),
        "integer" => l.t("whole number", "liczba całkowita"),
        "boolean" => l.t("yes or no", "tak albo nie"),
        "any" => l.t("anything", "dowolna"),
        other => other,
    }
}

fn diagnostics(ui: &mut Ui, l: Lang, data: &DeclaredData) {
    if data.usable && data.diagnostics.is_empty() {
        return;
    }
    card(
        ui,
        l.t("Schema diagnostics", "Diagnostyka schematu"),
        |ui| {
            if !data.usable {
                ui.colored_label(
                    theme::AMBER(),
                    l.t(
                        "Data unavailable for this schema",
                        "Dane niedostępne dla tego schematu",
                    ),
                );
            }
            let range = widgets::page_with_labels(
                ui,
                "diagnostics",
                data.diagnostics.len(),
                l.t("Previous diagnostics", "Poprzednia diagnostyka"),
                l.t("Next diagnostics", "Następna diagnostyka"),
            );
            for issue in &data.diagnostics[range] {
                ui.horizontal_wrapped(|ui| {
                    if let Some(row) = issue.row {
                        ui.weak(format!("{} {row}", l.t("Row", "Wiersz")));
                    }
                    if let Some(column) = &issue.column {
                        ui.strong(column);
                    }
                    ui.label(&issue.message);
                });
            }
        },
    );
}

/// How many rows of the file stand open before the fold.
const FIRST_ROWS: usize = 8;

/// A measured number is worded as Details words it, with the file's own digits in the hover.
fn value(ui: &mut Ui, data: &DeclaredData, kind: &str, cell: &str) {
    let number = data.number(cell).filter(|_| kind == "number");
    let short = number.map(|number| {
        let words = super::trust::figure(number);
        words.replace('.', &data.decimal_char.to_string())
    });
    match short {
        Some(short) if short != cell => {
            ui.label(short).on_hover_text(cell);
        }
        _ => {
            ui.label(cell);
        }
    }
}

fn table(ui: &mut Ui, l: Lang, data: &DeclaredData) {
    if !data.usable || data.rows.is_empty() {
        return;
    }
    card(ui, l.t("Data rows", "Wiersze danych"), |ui| {
        // A long file is folded to its first rows, so that what follows stays within reach.
        let folded = data.rows.len() > FIRST_ROWS && {
            let all = data.rows.len();
            // Polish keeps the number apart, so that no ending depends on it.
            let words = if l.0 {
                format!("Pokaż wszystkie wiersze ({all})")
            } else {
                format!("Show all {all} rows")
            };
            widgets::folding(words)
                .id_salt("all-rows")
                .show(ui, |_| {})
                .openness
                == 0.0
        };
        let range = if folded {
            0..FIRST_ROWS
        } else {
            widgets::page_with_labels(
                ui,
                "rows",
                data.rows.len(),
                l.t("Previous rows", "Poprzednie wiersze"),
                l.t("Next rows", "Następne wiersze"),
            )
        };
        egui::ScrollArea::horizontal().show(ui, |ui| {
            egui::Grid::new("table").striped(true).show(ui, |ui| {
                for field in &data.fields {
                    ui.strong(&field.name);
                }
                ui.end_row();
                for row in &data.rows[range] {
                    for (field, cell) in data.fields.iter().zip(row) {
                        value(ui, data, &field.kind, cell);
                    }
                    ui.end_row();
                }
            });
        });
    });
}
