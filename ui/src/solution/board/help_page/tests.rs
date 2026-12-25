use super::*;
use egui_kittest::{kittest::Queryable, Harness};

const EN: Lang = Lang(false);
const PL: Lang = Lang(true);

#[test]
fn every_word_and_mark_is_told_in_both_languages() {
    for (index, term) in Term::ALL.into_iter().enumerate() {
        let (word, meaning) = term.words(EN);
        let (polish, told) = term.words(PL);
        assert!(!word.is_empty() && !polish.is_empty(), "{term:?}");
        assert_ne!(meaning, told, "{term:?}");
        assert!(!Term::ALL[..index].contains(&term), "{term:?}");
    }
    assert_eq!(marks(EN).len(), marks(PL).len());
    assert!(marks(EN)
        .iter()
        .any(|(mark, _)| mark == "Challenged: a result disagrees"));
}

#[test]
fn help_begins_with_the_selected_thing_and_then_the_page() {
    let came = Came {
        page: Some(PageKind::Data),
        thing: Some(TreeTarget::View("seed-grid".into(), "fine".into())),
    };
    assert_eq!(entries(&came), [Term::Grid, Term::DataSet]);
    let same = Came {
        page: Some(PageKind::Run),
        thing: Some(TreeTarget::Experiment("seed-grid".into())),
    };
    assert_eq!(entries(&same), [Term::Experiment, Term::Run]);
    let once = Came {
        page: Some(PageKind::Lab),
        thing: Some(TreeTarget::Lab),
    };
    assert_eq!(entries(&once), [Term::Lab]);
    assert!(entries(&Came::default()).is_empty());
}

#[test]
fn help_itself_does_not_replace_what_was_on_screen_before() {
    let ctx = egui::Context::default();
    assert_eq!(came(&ctx), Came::default());
    track(&ctx, PageKind::Claim, None);
    let study = TreeTarget::Study("seed".into());
    track(&ctx, PageKind::Help, Some(&study));
    assert_eq!(came(&ctx).page, Some(PageKind::Claim));
    assert_eq!(came(&ctx).thing, None);
}

#[test]
fn the_page_holds_its_sections_and_asks_for_the_window_parts() {
    let mut h = Harness::builder()
        .with_size(egui::vec2(900., 6000.))
        .with_context_setup(theme::apply)
        .build_ui_state(
            |ui, asked: &mut Option<Ask>| {
                let came = Came {
                    page: Some(PageKind::Claim),
                    thing: None,
                };
                if let Some((ask, _)) = draw(ui, EN, &came, None) {
                    *asked = Some(ask);
                }
            },
            None,
        );
    for title in [
        "Where you were",
        "First steps",
        "What each part of the window is for",
        "What do these words mean?",
        "What the marks and states mean",
        "Keyboard shortcuts",
        "Page: Claim",
    ] {
        h.get_by_label(title);
    }
    h.get_by_label("Show the parts on the window").click();
    h.run();
    assert_eq!(*h.state(), Some(Ask::Parts));
}
