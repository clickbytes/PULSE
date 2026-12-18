use super::*;
use std::borrow::Cow;

/// One directed neighborhood per category. Every branch uses the same stroke and spacing.
pub(super) fn show<'a>(
    ui: &mut Ui,
    l: Lang,
    focus: &str,
    category: Category,
    rows: &'a [Cow<'_, Relationship>],
    inspected: Option<&(Direction, Relationship)>,
    name: impl Fn(&Endpoint) -> String,
) -> Option<&'a Relationship> {
    let node = ui.strong(focus);
    let direction = category.direction;
    let category_key = format!("{category:?}");
    let stroke = egui::Stroke::new(1.0, theme::ACCENT_TEXT());
    let mut previous = node.rect.bottom();
    let mut clicked = None;
    for edge in rows.iter().map(Cow::as_ref) {
        let endpoint = name(neighbor(edge, direction));
        ui.push_id(("branch", &category_key, edge_key(edge)), |ui| {
            ui.horizontal(|ui| {
                let (port, _) = ui.allocate_exact_size(egui::vec2(34., 22.), egui::Sense::hover());
                let y = port.center().y;
                let spine = port.left() + 8.;
                let tip = port.right() - 3.;
                let painter = ui.painter();
                painter.line_segment([egui::pos2(spine, previous), egui::pos2(spine, y)], stroke);
                let (source, target) = match direction {
                    Direction::Outgoing => (spine, tip),
                    Direction::Incoming => (tip, spine),
                };
                painter.arrow(
                    egui::pos2(source, y),
                    egui::vec2(target - source, 0.),
                    stroke,
                );
                previous = y;

                let selected =
                    inspected.is_some_and(|(side, value)| *side == direction && value == edge);
                let button = ui.add(egui::Button::selectable(selected, &endpoint).wrap());
                button.widget_info(|| {
                    let label = l.t("Inspect graph edge", "Sprawdź krawędź grafu");
                    egui::WidgetInfo::selected(
                        egui::Role::Button,
                        ui.is_enabled(),
                        selected,
                        format!("{label} · {} · {endpoint}", caption(l, category)),
                    )
                });
                if button.clicked() {
                    clicked = Some(edge);
                }
            });
        });
    }
    clicked
}
