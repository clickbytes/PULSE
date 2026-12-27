use super::super::common::window;
use super::*;
use egui_kittest::{kittest::Queryable, Harness};

const WORDS: [&str; 4] = [
    "Claim C-017, version 2",
    "4 things are missing · 5 need your decision",
    "On this computer · your files are not changed",
    "2 of 2 folders found",
];

fn drawn(ui: &mut Ui, picked: &mut Option<usize>) {
    let items: Vec<Item<'_>> = WORDS
        .iter()
        .enumerate()
        .map(|(index, text)| Item {
            icon: (index == 3).then_some(Icon::Projects),
            text,
            hint: "",
            tone: None,
            click: index == 1,
        })
        .collect();
    if let Some(index) = show(ui, &items, 2) {
        *picked = Some(index);
    }
}

#[test]
fn every_item_stays_in_the_window_and_the_last_ones_stand_at_the_end() {
    for width in [200.0, 700.0, 1440.0] {
        let mut h: Harness<'_, Option<usize>> = Harness::builder()
            .with_size(vec2(width, 300.))
            .with_context_setup(theme::apply)
            .build_ui_state(drawn, None);
        h.run();
        for words in WORDS {
            let rect = h.get_by_label(words).rect();
            assert_eq!(rect.height(), 22.0);
            assert!(rect.right() <= width, "{words} at {width}: {rect:?}");
        }
        h.get_by_label(WORDS[1]).click();
        h.run();
        assert_eq!(*h.state(), Some(1));
        if width > 1000.0 {
            assert!(h.get_by_label(WORDS[3]).rect().right() > width - 16.0);
        }
    }
}

#[test]
fn a_toned_item_in_the_top_bar_keeps_its_words_as_its_name() {
    let h = window(240.0, |ui| {
        let entry = Item {
            icon: Some(Icon::Alert),
            text: "Made-up test data",
            hint: "The data was invented for this example",
            tone: Some(Ink::Amber),
            click: false,
        };
        item(ui, &entry, Look::Title, 240.0);
    });
    assert_eq!(h.get_by_label("Made-up test data").rect().height(), 22.0);
}

#[test]
fn items_take_their_height_from_the_theme_and_keep_apart() {
    // The bar's rows touch each other, so only the readable theme can give them the least target.
    for (theme, bar, title) in [
        (theme::Theme::default(), 22.0, 24.0),
        (theme::readable(), 24.0, 24.0),
    ] {
        theme::with_local(theme, || {
            let h = window(240.0, |ui| {
                let entry = |text| Item {
                    icon: None,
                    text,
                    hint: "",
                    tone: None,
                    click: true,
                };
                item(ui, &entry("In the top bar"), Look::Title, 240.0);
                ui.add_space(8.0);
                show(ui, &WORDS.map(entry), 2);
            });
            let top = h.get_by_label("In the top bar").rect();
            assert_eq!(top.height(), title);
            let rects = WORDS.map(|words| h.get_by_label(words).rect());
            for (at, rect) in rects.iter().enumerate() {
                assert_eq!(rect.height(), bar);
                for other in &rects[at + 1..] {
                    let both = rect.intersect(*other);
                    assert!(both.width() <= 0.01 || both.height() <= 0.01, "{both:?}");
                }
            }
        });
    }
}

#[test]
fn the_words_of_the_bar_are_readable_on_its_ground_and_under_the_pointer() {
    for (theme, ground, least) in [
        // Violet, as it was: the hover is under the 4.5 of small text there.
        (
            theme::Theme::default(),
            theme::Theme::default().colors.accent,
            3.0,
        ),
        (theme::readable(), theme::readable().colors.chrome, 4.5),
    ] {
        theme::with_local(theme, || {
            let (bar, words) = inks();
            assert_eq!(bar, ground.0);
            let lit = bar.lerp_to_gamma(theme::TEXT(), LIT);
            for (name, ink, on) in [("rest", words, bar), ("hover", theme::TEXT(), lit)] {
                let ratio = theme::contrast(ink, on);
                println!("{name}: {ratio:.2}:1");
                assert!(ratio >= least, "{name}: {ratio:.2}:1");
            }
        });
    }
}
