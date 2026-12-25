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
                ui.label(format!("{} · {}", l.t("Shape", "Kształt"), data.shape.kind));
                for (label, binding) in [
                    ("X", data.shape.x.as_deref()),
                    (l.t("Group", "Grupa"), data.shape.group.as_deref()),
                    (l.t("Value", "Wartość"), data.shape.value.as_deref()),
                    (
                        l.t("Uncertainty", "Niepewność"),
                        data.shape.uncertainty.as_deref(),
                    ),
                ] {
                    if let Some(binding) = binding {
                        ui.label(format!("{label} · {binding}"));
                    }
                }
                if !data.shape.y.is_empty() {
                    ui.label(format!("Y · {}", data.shape.y.join(", ")));
                }
                let range = widgets::page_with_labels(
                    ui,
                    "fields",
                    data.fields.len(),
                    l.t("Previous columns", "Poprzednie kolumny"),
                    l.t("Next columns", "Następne kolumny"),
                );
                for field in &data.fields[range] {
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(&field.name);
                        ui.label(&field.kind);
                        if let Some(unit) = &field.unit {
                            ui.label(unit);
                        }
                        if let Some(title) = &field.title {
                            ui.weak(title);
                        }
                    });
                }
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

fn table(ui: &mut Ui, l: Lang, data: &DeclaredData) {
    if !data.usable || data.rows.is_empty() {
        return;
    }
    card(ui, l.t("Data rows", "Wiersze danych"), |ui| {
        let range = widgets::page_with_labels(
            ui,
            "rows",
            data.rows.len(),
            l.t("Previous rows", "Poprzednie wiersze"),
            l.t("Next rows", "Następne wiersze"),
        );
        egui::ScrollArea::horizontal().show(ui, |ui| {
            egui::Grid::new("table").striped(true).show(ui, |ui| {
                for field in &data.fields {
                    ui.strong(&field.name);
                }
                ui.end_row();
                for row in &data.rows[range] {
                    for cell in row {
                        ui.label(cell);
                    }
                    ui.end_row();
                }
            });
        });
    });
}
