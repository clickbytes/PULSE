use super::*;
use eframe::egui::{accesskit::Role, pos2, vec2, Key, Pos2};
use egui_kittest::{kittest::NodeT, kittest::Queryable, Harness};

/// What the paragraph returned, and the room it was given.
#[derive(Default)]
struct Seen {
    opened: Vec<&'static str>,
    room: f32,
}

const fn reference(label: &'static str, target: &'static str) -> Piece<'static> {
    Piece::Reference {
        label,
        target,
        hover: "",
    }
}

const SHORT: &[Piece<'static>] = &[
    Piece::Strong("The limit holds."),
    Piece::Text(" The error stays under it on the coarse grid ("),
    Piece::Reference {
        label: "F-057",
        target: "result:57",
        hover: "Error on the coarse grid",
    },
    Piece::Text(") and is over it at one point of the fine one, see "),
    reference("RUN-041", "run:41"),
    Piece::Text("."),
    Piece::Note("a"),
];
const SHORT_TEXT: &str = "The limit holds. The error stays under it on the coarse grid (F-057) \
and is over it at one point of the fine one, see RUN-041. [a]";

const LONG: &str = "the second replication run on the held out fine grid with the new solver";
const SPLIT: &[Piece<'static>] = &[
    Piece::Text("It was checked again in "),
    reference(LONG, "run:41"),
    Piece::Text(" and in "),
    reference("F-057", "result:57"),
    Piece::Text("."),
];

fn harness(width: f32, pieces: &'static [Piece<'static>]) -> Harness<'static, Seen> {
    let mut h = Harness::builder()
        .with_size(vec2(width, 600.0))
        .with_context_setup(theme::apply)
        .build_ui_state(
            move |ui, seen: &mut Seen| {
                seen.room = ui.available_width();
                seen.opened.extend(paragraph(ui, pieces, &Style::default()));
            },
            Seen::default(),
        );
    h.run();
    h
}

fn galley(h: &Harness<'_, Seen>, pieces: &[Piece<'_>]) -> std::sync::Arc<Galley> {
    let job = job(pieces, &Style::default(), h.state().room);
    h.ctx.fonts_mut(|fonts| fonts.layout_job(job))
}

fn click(h: &mut Harness<'_, Seen>, at: Pos2) {
    h.hover_at(at);
    h.drag_at(at);
    h.drop_at(at);
    h.run();
}

fn press(h: &mut Harness<'_, Seen>, key: Key) {
    h.key_press(key);
    h.run();
}

fn focused(h: &Harness<'_, Seen>, label: &str) -> bool {
    h.get_by_role_and_label(Role::Link, label)
        .accesskit_node()
        .is_focused()
}

#[test]
fn a_click_on_a_reference_returns_its_target() {
    let mut h = harness(700.0, SHORT);
    let at = h.get_by_role_and_label(Role::Link, "F-057").rect().center();
    click(&mut h, at);
    assert_eq!(h.state().opened, ["result:57"]);
    let at = h
        .get_by_role_and_label(Role::Link, "RUN-041")
        .rect()
        .center();
    click(&mut h, at);
    assert_eq!(h.state().opened, ["result:57", "run:41"]);
}

#[test]
fn plain_text_opens_nothing() {
    let mut h = harness(700.0, SHORT);
    let corner = h.get_by_label(SHORT_TEXT).rect().min + vec2(4.0, 4.0);
    click(&mut h, corner);
    assert!(h.state().opened.is_empty());
}

#[test]
fn tab_reaches_each_reference_and_enter_or_space_opens_it() {
    let mut h = harness(700.0, SHORT);
    press(&mut h, Key::Tab);
    assert!(focused(&h, "F-057"));
    press(&mut h, Key::Enter);
    press(&mut h, Key::Tab);
    assert!(focused(&h, "RUN-041"));
    press(&mut h, Key::Space);
    assert_eq!(h.state().opened, ["result:57", "run:41"]);
}

#[test]
fn a_screen_reader_can_open_a_reference() {
    let mut h = harness(700.0, SHORT);
    h.get_by_role_and_label(Role::Link, "RUN-041")
        .click_accesskit();
    h.run();
    assert_eq!(h.state().opened, ["run:41"]);
}

#[test]
fn a_reference_on_two_rows_works_on_both_and_takes_one_tab() {
    let mut h = harness(300.0, SPLIT);
    let start: usize = "It was checked again in ".len();
    let origin = h.get_by_role(Role::Label).rect().min.to_vec2();
    let rows: Vec<Rect> = runs(&galley(&h, SPLIT), start..start + LONG.len())
        .map(|run| run.translate(origin))
        .collect();
    assert!(rows.len() >= 2, "{rows:?}");
    for row in &rows {
        click(&mut h, row.center());
    }
    assert_eq!(h.state().opened, vec!["run:41"; rows.len()]);

    // One node, over all its rows.
    let node = h.get_by_role_and_label(Role::Link, LONG).rect();
    assert!(node.top() <= rows[0].top() + 0.5);
    assert!(node.bottom() >= rows[rows.len() - 1].bottom() - 0.5);

    press(&mut h, Key::Tab);
    assert!(focused(&h, LONG));
    press(&mut h, Key::Tab);
    assert!(focused(&h, "F-057"));
}

#[test]
fn the_hover_text_shows_under_the_pointer_and_describes_the_link() {
    let mut h = harness(700.0, SHORT);
    let link = h.get_by_role_and_label(Role::Link, "F-057");
    assert_eq!(
        link.accesskit_node().description().as_deref(),
        Some("Error on the coarse grid")
    );
    let at = link.rect().center();
    h.hover_at(at);
    for _ in 0..8 {
        h.step();
    }
    h.get_by_label("Error on the coarse grid");
}

#[test]
fn the_keyboard_sees_the_hover_text_too() {
    let mut h = harness(700.0, SHORT);
    press(&mut h, Key::Tab);
    h.get_by_label("Error on the coarse grid");
}

#[test]
fn the_text_is_read_whole_and_each_reference_is_a_link() {
    let h = harness(700.0, SHORT);
    h.get_by_label(SHORT_TEXT);
    h.get_by_role_and_label(Role::Link, "F-057");
    h.get_by_role_and_label(Role::Link, "RUN-041");
}

#[test]
fn all_pieces_stand_on_one_baseline_and_the_note_above_it() {
    let h = harness(700.0, SHORT);
    let galley = galley(&h, SHORT);
    let baseline = galley.rows[0].glyphs[0].pos.y;
    let mut notes = 0;
    for row in &galley.rows {
        for glyph in &row.glyphs {
            if glyph.font_height < galley.rows[0].glyphs[0].font_height - 1.0 {
                assert!(glyph.pos.y < baseline - 3.0, "{} {baseline}", glyph.pos.y);
                notes += 1;
            } else {
                assert_eq!(glyph.pos.y, baseline, "{:?}", glyph.chr);
            }
        }
        assert!((row.size.y - 26.0).abs() < 0.5);
    }
    assert_eq!(notes, 1);
}

#[test]
fn the_paragraph_is_never_wider_than_the_column_or_the_room() {
    const WIDE: &[Piece<'static>] = &[
        Piece::Text("A sentence long enough to wrap several times in any of the widths, with "),
        reference("F-057", "result:57"),
        Piece::Text(" and a word without any place to break: "),
        Piece::Strong(
            "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz",
        ),
        Piece::Text(" before it goes on to the end of the paragraph."),
    ];
    for width in [300.0, 600.0, 1000.0] {
        let h = harness(width, WIDE);
        let limit = h.state().room.min(Style::default().column);
        let rect = h.get_by_role(Role::Label).rect();
        assert!(rect.width() <= limit + 0.5, "{width}: {}", rect.width());
        for row in &galley(&h, WIDE).rows {
            assert!(
                row.rect().right() <= limit + 0.5,
                "{width}: {:?}",
                row.rect()
            );
        }
    }
}

#[test]
fn an_english_line_at_the_trial_values_holds_no_more_than_80_characters() {
    const SAMPLE: &[Piece<'static>] = &[Piece::Text(
        "The measured error of the solver stays below the agreed limit on the coarse grid, \
         but one point of the fine grid is over it. The claim was therefore narrowed to the \
         range that both runs cover, and the remaining question is whether the difference \
         comes from the mesh, from the time step or from the way the reference solution was \
         computed. A further run with half the step would tell these apart at a small cost, \
         and it should be written down before anyone looks at its result.",
    )];
    let h = harness(800.0, SAMPLE);
    let galley = galley(&h, SAMPLE);
    // The last row is as short as the text happens to leave it.
    let full = &galley.rows[..galley.rows.len() - 1];
    let chars: usize = full.iter().map(|row| row.glyphs.len()).sum();
    let average = chars as f32 / full.len() as f32;
    println!("average {average} characters on {} rows", full.len());
    assert!((45.0..=80.0).contains(&average), "{average}");
}

#[test]
fn a_reference_at_the_end_of_a_broken_line_of_text_is_still_found() {
    const BROKEN: &[Piece<'static>] = &[
        Piece::Text("First line.\nSecond: "),
        reference("F-057", "result:57"),
    ];
    let mut h = harness(700.0, BROKEN);
    let node = h.get_by_role_and_label(Role::Link, "F-057").rect();
    assert!(node.top() >= h.get_by_role(Role::Label).rect().top() + 20.0);
    assert!(node.left() > pos2(20.0, 0.0).x);
    click(&mut h, node.center());
    assert_eq!(h.state().opened, ["result:57"]);
}

#[test]
fn a_record_code_is_not_broken_at_its_hyphen() {
    // No space to break at: with a plain hyphen the row would end after "F-".
    const TIGHT: &[Piece<'static>] = &[Piece::Text("abcdefghij,"), reference("F-057", "result:57")];
    let h = harness(700.0, TIGHT);
    let whole = h.get_by_role(Role::Label).rect().width();
    let style = Style {
        column: whole - 6.0,
        ..Style::default()
    };
    let galley = h
        .ctx
        .fonts_mut(|fonts| fonts.layout_job(job(TIGHT, &style, 700.0)));
    assert_eq!(galley.rows.len(), 2);
    assert_eq!(galley.rows[1].glyphs[0].chr, 'F');
    // The names keep the plain hyphen.
    h.get_by_label("abcdefghij,F-057");
    h.get_by_role_and_label(Role::Link, "F-057");
    assert_eq!(whole_codes("well-known R-023"), "well-known R\u{2011}023");
}

#[test]
fn the_hover_words_of_a_reference_describe_it_and_the_code_stays_its_name() {
    let h = harness(700.0, SHORT);
    let link = h.get_by_role_and_label(Role::Link, "F-057");
    assert_eq!(
        link.accesskit_node().description().as_deref(),
        Some("Error on the coarse grid")
    );
    let bare = h.get_by_role_and_label(Role::Link, "RUN-041");
    assert_eq!(bare.accesskit_node().description(), None);
}

#[test]
fn a_note_mark_is_set_apart_from_the_word_before_it() {
    let h = harness(700.0, SHORT);
    h.get_by_label(SHORT_TEXT);
    assert!(h.query_by_label_contains("041.a").is_none());
}
