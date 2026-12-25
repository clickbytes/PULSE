use super::*;
use egui_kittest::{kittest::Queryable, Harness};

const EN: Lang = Lang(false);
const PL: Lang = Lang(true);

#[test]
fn the_tables_hold_every_registered_panel_and_page_in_both_languages() {
    for l in [EN, PL] {
        let panels = panel_rows(l, &Layout::default());
        assert_eq!(panels.len(), Panel::all().count());
        assert!(panels.iter().flatten().all(|cell| !cell.is_empty()));
        let pages = page_rows(l);
        assert_eq!(pages.len(), PageKind::all().count());
        assert!(pages.iter().flatten().all(|cell| !cell.is_empty()));
        for context in Follows::ALL {
            let words = [
                context.name(l),
                context.what(l),
                context.holds(l),
                context.lives(l),
            ];
            assert!(words.iter().all(|word| !word.is_empty()));
        }
    }
}

#[test]
fn a_panel_row_says_whether_it_is_open_now_and_marks_the_example() {
    let mut layout = Layout::default();
    assert_eq!(state(EN, &layout, Panel::Lab), "open");
    assert_eq!(state(EN, &layout, Panel::Find), "closed");
    layout.apply(LayoutCommand::Show(Panel::Find));
    assert_eq!(state(EN, &layout, Panel::Find), "open");
    assert_eq!(state(EN, &layout, Panel::Lab), "closed");
    assert_eq!(state(EN, &layout, Panel::Work), "closed · example only");
}

#[test]
fn the_page_lists_the_commands_and_asks_for_the_overlay() {
    let mut h = Harness::builder()
        .with_size(egui::vec2(900., 2400.))
        .with_context_setup(theme::apply)
        .build_ui_state(
            |ui, asked: &mut bool| {
                *asked |= draw(ui, EN, &Layout::default());
            },
            false,
        );
    h.get_by_label("Show window parts");
    h.get_by_label("Needs attention");
    h.get_by_label("Show it on the window").click();
    h.run();
    assert!(*h.state());
}
