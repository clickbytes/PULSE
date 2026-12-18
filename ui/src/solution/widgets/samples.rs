use super::*;

type Sample<'a> = (&'a str, Option<f64>);

#[derive(Clone, Copy)]
struct PageAnchor {
    frame: u64,
    rank: Option<usize>,
    missing_only: bool,
}

pub(in crate::solution) fn series(
    ui: &mut Ui,
    l: Lang,
    s: &Series,
    stats: &SeriesStats,
    current: Option<&str>,
    out: &mut Option<Navigate>,
) {
    summary(ui, l, s, stats);
    let disclosure = ui.collapsing(
        l.t(
            "Samples · absolute magnitude",
            "Próbki · wartość bezwzględna",
        ),
        |ui| {
            let filter = ui.make_persistent_id("missing-samples");
            let mut missing_only = ui.data(|d| d.get_temp::<bool>(filter)).unwrap_or_default();
            reveal_focus(ui.checkbox(&mut missing_only, l.t("Missing only", "Tylko brakujące")));
            if missing_only
                && current.is_some_and(|id| s.samples.get(id).is_some_and(Option::is_some))
            {
                ui.weak(l.t(
                    "Selected sample is filtered out",
                    "Wybrana próbka jest ukryta",
                ));
                if reveal_focus(ui.button(l.t("Restore source series", "Przywróć serię źródłową")))
                    .clicked()
                {
                    missing_only = false;
                }
            }
            ui.data_mut(|d| d.insert_temp(filter, missing_only));
            let count = stats.count(missing_only);
            follow_selection(
                ui,
                current.and_then(|id| stats.rank(id, missing_only)),
                missing_only,
            );
            if count == 0 {
                ui.weak(l.t(
                    "No samples match the filter",
                    "Brak próbek pasujących do filtra",
                ));
                return;
            }
            let range = page_with_labels(
                ui,
                ("samples", missing_only),
                count,
                l.t("Previous samples", "Poprzednie próbki"),
                l.t("Next samples", "Następne próbki"),
            );
            let shown: Vec<_> = stats
                .ids(range, missing_only)
                .filter_map(|id| s.samples.get(id).map(|value| (id, *value)))
                .collect();
            if !shown.is_empty() {
                plot(ui, l, s, &shown, current, out, stats.magnitude_limit);
            }
            table(ui, l, s, &shown, current, out);
        },
    );
    reveal_focus(disclosure.header_response);
    if let Some(id) = current {
        let value = match s.samples.get(id) {
            Some(value) => value_text(l, *value, &s.unit),
            None => l.t("unavailable", "niedostępna").into(),
        };
        ui.strong(format!(
            "{}  ·  {id}  ·  {value}",
            l.t("Selected sample", "Wybrana próbka")
        ));
    }
}

fn follow_selection(ui: &mut Ui, rank: Option<usize>, missing_only: bool) {
    let id = ui.make_persistent_id("sample-page-anchor");
    let cursor = ui.make_persistent_id(("samples", missing_only));
    let frame = ui.ctx().cumulative_frame_nr();
    ui.data_mut(|data| {
        let recenter = data.get_temp::<PageAnchor>(id).is_none_or(|old| {
            old.rank != rank
                || old.missing_only != missing_only
                || frame.saturating_sub(old.frame) > 1
        });
        if let Some(rank) = rank.filter(|_| recenter) {
            data.insert_temp(cursor, rank / PAGE_SIZE);
        }
        data.insert_temp(
            id,
            PageAnchor {
                rank,
                frame,
                missing_only,
            },
        );
    });
}

fn value_text(l: Lang, value: Option<f64>, unit: &str) -> String {
    value.map_or_else(
        || l.t("missing", "brak").into(),
        |value| format!("{value} {unit}"),
    )
}

fn table(
    ui: &mut Ui,
    l: Lang,
    s: &Series,
    shown: &[Sample<'_>],
    current: Option<&str>,
    out: &mut Option<Navigate>,
) {
    egui::Grid::new("sample-table")
        .num_columns(2)
        .max_col_width((ui.available_width() - ui.spacing().item_spacing.x) / 2.)
        .striped(true)
        .show(ui, |ui| {
            ui.strong(l.t("Sample", "Próbka"));
            ui.strong(l.t("Source value", "Wartość źródłowa"));
            ui.end_row();
            for &(id, value) in shown {
                let selected = current == Some(id);
                let text = value_text(l, value, &s.unit);
                let row = ui.make_persistent_id(("sample-row", id));
                let response = reveal_focus(
                    ui.scope_builder(egui::UiBuilder::new().scope_id(row), |ui| {
                        ui.add(egui::Button::selectable(selected, id).wrap())
                    })
                    .inner,
                );
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::Role::Button,
                        ui.is_enabled(),
                        selected,
                        format!("{id}  ·  {text}"),
                    )
                });
                if response.clicked() {
                    *out = Some(Navigate::Sample(id.to_owned()));
                }
                if value.is_none() {
                    ui.colored_label(theme::AMBER(), text);
                } else {
                    ui.label(text);
                }
                ui.end_row();
            }
        });
}

fn plot(
    ui: &mut Ui,
    l: Lang,
    s: &Series,
    shown: &[Sample<'_>],
    current: Option<&str>,
    out: &mut Option<Navigate>,
    limit: f64,
) {
    let threshold = s.threshold.abs();
    let label = format!(
        "{} ({})",
        l.t(
            "Absolute magnitude by sample",
            "Wartość bezwzględna według próbki"
        ),
        s.unit
    );
    ui.weak(format!(
        "{label} · 0–{limit} · {}",
        l.t("× missing", "× brak")
    ));
    ui.weak(format!(
        "{} {threshold} {}",
        l.t(
            "Dashed line · threshold magnitude",
            "Linia przerywana · wartość bezwzględna progu"
        ),
        s.unit
    ));

    let (area, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().max(1.), 96.),
        egui::Sense::CLICK,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
    let baseline = area.bottom() - 13.;
    let slot = area.width() / shown.len() as f32;
    let painter = ui.painter_at(area);
    let height = |magnitude: f64| {
        (magnitude / if limit == 0. { 1. } else { limit }) as f32 * (baseline - area.top() - 4.)
    };
    painter.hline(
        area.x_range(),
        baseline,
        (1., ui.visuals().weak_text_color()),
    );
    for (index, &(id, value)) in shown.iter().enumerate() {
        let left = area.left() + index as f32 * slot;
        let x = left + slot / 2.;
        let selected = current == Some(id);
        if selected {
            let band = egui::Rect::from_min_max(
                egui::pos2(left, area.top()),
                egui::pos2(left + slot, area.bottom()),
            );
            painter.rect_stroke(
                band.shrink(1.),
                2.,
                (1., theme::ACCENT_TEXT()),
                egui::StrokeKind::Inside,
            );
        }
        if let Some(value) = value {
            painter.line_segment(
                [
                    egui::pos2(x, baseline),
                    egui::pos2(x, baseline - height(value.abs()).max(1.)),
                ],
                ((slot * 0.4).clamp(1., 18.), theme::ACCENT_TEXT()),
            );
        } else {
            for sign in [-1., 1.] {
                painter.line_segment(
                    [
                        egui::pos2(x - 3., baseline + 7. + sign * 3.),
                        egui::pos2(x + 3., baseline + 7. - sign * 3.),
                    ],
                    (1., theme::AMBER()),
                );
            }
        }
    }
    let y = baseline - height(threshold);
    let mut x = area.left();
    while x < area.right() {
        painter.hline(x..=(x + 5.).min(area.right()), y, (1., theme::AMBER()));
        x += 9.;
    }
    let index_at = |pos: egui::Pos2| (((pos.x - area.left()) / slot) as usize).min(shown.len() - 1);
    if let Some(pos) = response.hover_pos() {
        let (id, value) = shown[index_at(pos)];
        response
            .clone()
            .on_hover_text(format!("{id} · {}", value_text(l, value, &s.unit)));
    }
    if let Some(pos) = response
        .interact_pointer_pos()
        .filter(|_| response.clicked())
    {
        *out = Some(Navigate::Sample(shown[index_at(pos)].0.to_owned()));
    }
}
