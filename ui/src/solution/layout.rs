//! Portable order, contextual priorities and local visibility are separate.
use super::*;
use widgets::{reveal_focus, Lang};

fn portable(widgets: &[Widget]) -> &[Widget] {
    if widgets.is_empty() {
        &Widget::ALL
    } else {
        widgets
    }
}

pub(super) fn review(ui: &mut Ui, l: Lang, m: &Manifest) {
    let order = portable(&m.widgets);
    let title = l.t("Portable dashboard", "Pulpit rozwiązania");
    if widgets::disclosure(
        ui,
        "wizard-dashboard",
        &format!("{title} · {}", order.len()),
    ) {
        ui.weak(if m.widgets.is_empty() {
            l.t("Default order", "Domyślna kolejność")
        } else {
            l.t("Order in the file", "Kolejność w pliku")
        });
        for (i, &widget) in order.iter().enumerate() {
            ui.label(format!("{} · {}", i + 1, l.title(widget)));
        }
        ui.weak(l.t(
            "Local visibility settings stay on this device.",
            "Lokalne ustawienia widoczności pozostają na tym urządzeniu.",
        ));
    }
}

pub(super) fn visible<'a>(
    widgets: &'a [Widget],
    hidden: &'a [Widget],
    pinned: bool,
    comparing: bool,
) -> impl Iterator<Item = Widget> + 'a {
    let priority = [
        pinned.then_some(Widget::Measurements),
        comparing.then_some(Widget::Changes),
    ];
    priority
        .into_iter()
        .flatten()
        .chain(
            portable(widgets)
                .iter()
                .copied()
                .filter(move |k| !priority.contains(&Some(*k))),
        )
        .filter(move |k| !hidden.contains(k) || pinned && *k == Widget::Measurements)
}

pub(super) fn empty(ui: &mut Ui, l: Lang) -> bool {
    ui.weak(l.t(
        "All dashboard widgets are hidden locally.",
        "Wszystkie widżety pulpitu są lokalnie ukryte.",
    ));
    ui.weak(l.t(
        "Visibility is shared across solutions on this device.",
        "Ustawienia widoczności są wspólne dla rozwiązań na tym urządzeniu.",
    ));
    reveal_focus(ui.button(l.t(
        "Unhide these widgets on this device",
        "Odkryj te widżety na tym urządzeniu",
    )))
    .clicked()
}

pub(super) fn restore(hidden: &mut Vec<Widget>, widgets: &[Widget]) {
    hidden.retain(|kind| !portable(widgets).contains(kind));
}

#[cfg(test)]
mod tests {
    use super::*;
    use Widget::*;

    #[test]
    fn portable_order_and_temporary_overrides_leave_local_choices_intact() {
        let chosen = [Queue, Overview];
        let mut hidden = vec![Measurements, Changes, Queue, Overview, Dependencies];
        assert_eq!(
            visible(&[], &[], false, false).collect::<Vec<_>>(),
            Widget::ALL
        );
        assert!(visible(&chosen, &hidden, false, false).next().is_none());
        assert_eq!(
            visible(&chosen, &hidden, true, true).collect::<Vec<_>>(),
            [Measurements]
        );
        restore(&mut hidden, &chosen);
        assert_eq!(hidden, [Measurements, Changes, Dependencies]);
        assert_eq!(
            visible(&chosen, &hidden, false, false).collect::<Vec<_>>(),
            chosen
        );
        assert_eq!(
            visible(&chosen, &[], true, true).collect::<Vec<_>>(),
            [Measurements, Changes, Queue, Overview]
        );
        assert_eq!(
            visible(&[Timeline, Changes, Measurements], &[], true, true).collect::<Vec<_>>(),
            [Measurements, Changes, Timeline]
        );
    }
}
