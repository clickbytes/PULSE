//! The Details pane for the selected point of a measurements page.
use super::*;
use pulse::command::ExperimentFocus;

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
    let over = (l.t("Over the limit", "Ponad limitem"), Ink::Rose);
    let name = |ui: &mut Ui| {
        look::token(ui, id, Ink::Text);
        ui.weak(format!("{} · {project}", l.t("Point", "Punkt")));
    };
    let states = [over];
    super::head_lines(ui, name, if sample.exceeds { &states } else { &[] });
    let method = exp.evaluation.method.unit();
    let unit = if method == "percent" { "%" } else { method };
    let title = l.t("About this item", "O tym elemencie");
    view_pane::show_words(ui, "details-about", title, None, true, |ui| {
        let value = widgets::residuals::signed(sample.value, method);
        look::key_value(ui, l.t("Difference", "Różnica"), &value, |_| {});
        let limit = format!("{} {unit}", exp.evaluation.threshold);
        look::key_value(ui, l.t("Allowed", "Dozwolone"), &limit, |_| {});
        look::key_value(ui, l.t("Grid", "Siatka"), &focus.view, |_| {});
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
