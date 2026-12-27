//! The Details pane for the selected point of a measurements page.
use super::*;
use crate::solution::board::{experiments, measurements};
use pulse::{command::ExperimentFocus, rules::Method, solution::experiment::Experiment};

/// The selected point, where the open page is about points.
pub(super) fn focus(b: &Board<'_>) -> Option<ExperimentFocus> {
    let focus = match b.open_page.as_ref() {
        Some(Page::Sample(location, _)) => location.experiment.as_ref(),
        Some(Page::Workspace(PageKind::Data, location)) => location.experiment.as_ref(),
        Some(_) => return None,
        None => b.nav.current.experiment.as_ref(),
    }?;
    let exp = b.w.view.experiments.get(&focus.id)?;
    let view = exp.evaluation.views.get(&focus.view)?;
    let sample = focus.sample.as_ref()?;
    let rank = view.ids.iter().position(|id| id == sample)?;
    Some(ExperimentFocus {
        rank: Some(rank),
        ..focus.clone()
    })
}

pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui, focus: &ExperimentFocus) {
    let (l, w) = (b.l, b.w);
    let Some(exp) = w.view.experiments.get(&focus.id) else {
        return;
    };
    let Some(id) = focus.visible_sample() else {
        return;
    };
    let Some(sample) = exp.evaluation.samples.get(id) else {
        return;
    };
    let project = study(w, &exp.node).map_or(exp.node.as_str(), |node| &node.name);
    let over = (l.t("over the limit", "ponad limitem"), Ink::Rose);
    let name = |ui: &mut Ui| {
        look::token(ui, id, Ink::Text);
        ui.weak(format!("{} {project}", l.t("Point in", "Punkt w")));
    };
    let states = [over];
    super::head_lines(ui, name, if sample.exceeds { &states } else { &[] });
    let title = l.t("About this item", "O tym elemencie");
    view_pane::show_words(ui, "details-about", title, None, true, |ui| {
        super::strong(ui, &format!("{} {id}", l.t("Point", "Punkt")));
        ui.add(egui::Label::new(verdict(l, exp, &focus.view, sample.exceeds)).wrap());
        let (short, exact) = values(l, w, exp, &focus.view, id);
        ui.add(egui::Label::new(short).wrap()).on_hover_text(exact);
        let alias = &exp.evaluation.dataset.alias;
        let data = format!("{} {alias}", l.t("data set", "zbiór danych"));
        look::key_value(ui, l.t("Version", "Wersja"), &data, |_| {});
        let held: Vec<_> = exp
            .evaluation
            .views
            .iter()
            .filter(|(_, view)| view.ids.iter().any(|held| held == id))
            .map(|(name, _)| name.as_str())
            .collect();
        let views = l.t("on the views:", "w widokach:");
        super::weak(ui, format!("{views} {}", held.join(", ")));
        let unit = match exp.evaluation.method.unit() {
            "percent" => "%",
            unit => unit,
        };
        super::weak(
            ui,
            format!(
                "{} {} {} {unit}",
                widgets::residuals::signed(sample.value, unit),
                l.t("against a limit of", "przy granicy"),
                exp.evaluation.threshold,
            ),
        );
    });
    trust::focus_section(b, ui, focus, trust::Room::Details);
    look::hairline(ui);
    look::label(ui, l.t("Links", "Powiązania"));
    let data = TreeTarget::Dataset(focus.id.clone());
    let words = format!(
        "{} {}",
        l.t("a point of", "punkt zbioru"),
        exp.evaluation.dataset.alias
    );
    if widgets::reveal_focus(ui.link(words)).clicked() {
        b.detail_action = Some((data, Action::Open));
    }
    let sentence = format!(
        "{} {}/{}.",
        l.t(
            "Recalculated by PULSE from a row of",
            "Przeliczone przez PULSE z wiersza pliku"
        ),
        exp.repo,
        exp.dataset.path
    );
    origin_of(b, ui, &sentence, &[]);
}

/// One sentence on where the point stands among those of its view.
fn verdict(l: Lang, exp: &Experiment, view: &str, exceeds: bool) -> String {
    let count = exp
        .evaluation
        .views
        .get(view)
        .map_or(0, |view| view.exceedances.len());
    match (exceeds, count) {
        (false, _) => l.t("Within the limit.", "W granicy.").to_owned(),
        (true, 1) if l.0 => format!("Jedyny punkt widoku {view} ponad limitem."),
        (true, 1) => format!("The one point of the {view} view over the limit."),
        (true, _) if l.0 => format!("Jeden z {count} punktów widoku {view} ponad limitem."),
        (true, _) => format!("One of {count} points of the {view} view over the limit."),
    }
}

/// The point's row of the measurements table, under the table's own column heads. Where the
/// description of the data names the horizontal quantity, it stands as on the chart. The first
/// words are rounded to read, the second exact as in the table.
fn values(l: Lang, w: &SolutionView, exp: &Experiment, view: &str, id: &str) -> (String, String) {
    let Some(row) = measurements::rows(exp, view)
        .into_iter()
        .find(|row| row.sample == id)
    else {
        return Default::default();
    };
    let heads = measurements::columns(l, exp.evaluation.method);
    let source = format!("{}/{}", exp.repo, exp.dataset.path);
    let declared = w
        .view
        .declared_data
        .get(&source)
        .filter(|_| exp.evaluation.method == Method::ExpV1);
    let across = declared
        .and_then(|declared| experiments::across_at(declared, &exp.evaluation.dataset.key, id));
    // Another column than `s` on the axis is said beside `s`, not instead of it.
    let in_place = declared.is_some_and(|declared| declared.shape.x.as_deref() == Some("s"));
    let difference = row.cells.len().saturating_sub(1);
    let line = |rounded: bool| {
        heads
            .iter()
            .skip(1)
            .zip(&row.cells)
            .enumerate()
            .map(|(index, (head, cell))| {
                // The difference is already rounded, and keeps its sign.
                let cell = match cell.parse::<f64>() {
                    Ok(value) if rounded && index != difference => trust::figure(value),
                    _ => cell.clone(),
                };
                match &across {
                    Some(words) if index == 0 && in_place => words.clone(),
                    Some(words) if index == 0 => format!("{words} · {head}: {cell}"),
                    _ => format!("{head}: {cell}"),
                }
            })
            .collect::<Vec<_>>()
            .join(" · ")
    };
    (line(true), line(false))
}
