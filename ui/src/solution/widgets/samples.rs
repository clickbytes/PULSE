use super::*;
use pulse::verification::CheckResult;

#[cfg(test)]
mod tests;

type Sample<'a> = (&'a str, Option<f64>);
#[derive(Clone, Copy)]
struct Scale {
    limit: f64,
    signed: bool,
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
    let mode = ui.make_persistent_id("signed-sample-limit");
    let mut signed = ui.data(|d| d.get_temp::<bool>(mode)).unwrap_or_default();
    let title = if signed {
        l.t("Samples · signed limit", "Próbki · próg ze znakiem")
    } else {
        l.t(
            "Samples · absolute magnitude",
            "Próbki · wartość bezwzględna",
        )
    };
    let disclosure = egui::CollapsingHeader::new(title)
        .id_salt("sample-disclosure")
        .show(ui, |ui| {
            ui.weak(l.t(
                "The full series and threshold set the scale. Short marks show values close to zero.",
                "Skalę wyznaczają cała seria i próg. Krótkie kreski oznaczają wartości bliskie zeru.",
            ));
            let filter = ui.make_persistent_id("missing-samples");
            let mut missing_only = ui.data(|d| d.get_temp::<bool>(filter)).unwrap_or_default();
            ui.horizontal_wrapped(|ui| {
                reveal_focus(ui.checkbox(&mut missing_only, l.t("Missing only", "Tylko brakujące")));
                reveal_focus(ui.checkbox(&mut signed, l.t("Show signed limit", "Pokaż próg ze znakiem")));
            });
            ui.data_mut(|d| d.insert_temp(mode, signed));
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
                "sample-page-anchor",
                ("samples", missing_only),
                current.and_then(|id| stats.rank(id, missing_only)),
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
                plot(ui, l, s, &shown, current, out, Scale { signed, limit: stats.magnitude_limit });
            }
            table(ui, l, s, &shown, current, out, signed);
        });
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
        if signed {
            ui.label(format!(
                "{} · {}",
                l.t(
                    "Selected sample signed check",
                    "Sprawdzenie wybranej próbki ze znakiem"
                ),
                status_text(
                    l,
                    signed_check(s.samples.get(id).copied().flatten(), s.threshold)
                ),
            ));
        }
    }
}

fn signed_check(value: Option<f64>, threshold: f64) -> CheckResult {
    CheckResult::signed_upper(value, threshold)
}

fn status_text(l: Lang, result: CheckResult) -> &'static str {
    match result {
        CheckResult::AboveThreshold => l.t("above signed threshold", "powyżej progu ze znakiem"),
        CheckResult::AtOrBelowThreshold => l.t(
            "at or below signed threshold",
            "na progu ze znakiem lub poniżej",
        ),
        CheckResult::Unavailable => l.t("check unavailable", "sprawdzenie niedostępne"),
    }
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
    signed: bool,
) {
    let width = (ui.available_width() - ui.spacing().item_spacing.x).max(1.);
    // Reserve room for the check explanation while allowing long IDs to wrap.
    let id_width = if signed { width * 0.3 } else { width * 0.5 };
    egui::Grid::new("sample-table")
        .num_columns(2)
        .max_col_width(width - id_width)
        .striped(true)
        .show(ui, |ui| {
            ui.strong(l.t("Sample", "Próbka"));
            ui.strong(l.t("Source value", "Wartość źródłowa"));
            ui.end_row();
            for &(id, value) in shown {
                let selected = current == Some(id);
                let mut text = value_text(l, value, &s.unit);
                if signed {
                    text.push_str(" · ");
                    text.push_str(status_text(l, signed_check(value, s.threshold)));
                }
                let row = ui.make_persistent_id(("sample-row", id));
                let response = reveal_focus(
                    ui.scope_builder(egui::UiBuilder::new().scope_id(row), |ui| {
                        ui.set_max_width(id_width);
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

fn bar(x: f32, baseline: f32, end: f32, width: f32) -> ([egui::Pos2; 2], f32) {
    if (end - baseline).abs() < 1. {
        let half = width / 2.;
        ([egui::pos2(x - half, end), egui::pos2(x + half, end)], 2.)
    } else {
        ([egui::pos2(x, baseline), egui::pos2(x, end)], width)
    }
}

fn plot(
    ui: &mut Ui,
    l: Lang,
    s: &Series,
    shown: &[Sample<'_>],
    current: Option<&str>,
    out: &mut Option<Navigate>,
    scale: Scale,
) {
    let limit = scale.limit;
    let (label, range, threshold, threshold_label) = if scale.signed {
        (
            l.t("Signed value by sample", "Wartość ze znakiem według próbki"),
            format!("[{}, {limit}]", if limit == 0. { 0. } else { -limit }),
            s.threshold,
            l.t(
                "Dashed line · signed threshold",
                "Linia przerywana · próg ze znakiem",
            ),
        )
    } else {
        (
            l.t(
                "Absolute magnitude by sample",
                "Wartość bezwzględna według próbki",
            ),
            format!("0–{limit}"),
            s.threshold.abs(),
            l.t(
                "Dashed line · threshold magnitude",
                "Linia przerywana · wartość bezwzględna progu",
            ),
        )
    };
    let label = format!("{label} ({})", s.unit);
    ui.weak(format!(
        "{label} · {range} · {}",
        l.t("× missing", "× brak")
    ));
    ui.weak(format!("{threshold_label} {threshold} {}", s.unit));
    if scale.signed {
        ui.weak(l.t(
            "Highlighted bars exceed the signed threshold.",
            "Wyróżnione słupki przekraczają próg ze znakiem.",
        ));
    }

    let (area, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().max(1.), 96.),
        egui::Sense::CLICK,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
    let bottom = area.bottom() - 13.;
    let top = area.top() + 4.;
    let baseline = if scale.signed {
        (top + bottom) / 2.
    } else {
        bottom
    };
    let slot = area.width() / shown.len() as f32;
    let painter = ui.painter_at(area);
    let y = |value: f64| {
        baseline - (value / if limit == 0. { 1. } else { limit }) as f32 * (baseline - top)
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
            let (end, color) = if scale.signed {
                let color = if signed_check(Some(value), s.threshold) == CheckResult::AboveThreshold
                {
                    theme::ROSE()
                } else {
                    theme::ACCENT_TEXT()
                };
                (y(value), color)
            } else {
                (y(value.abs()), theme::ACCENT_TEXT())
            };
            let (points, width) = bar(x, baseline, end, (slot * 0.4).clamp(1., 18.));
            painter.line_segment(points, (width, color));
        } else {
            for sign in [-1., 1.] {
                painter.line_segment(
                    [
                        egui::pos2(x - 3., bottom + 7. + sign * 3.),
                        egui::pos2(x + 3., bottom + 7. - sign * 3.),
                    ],
                    (1., theme::AMBER()),
                );
            }
        }
    }
    let y = y(threshold);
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
