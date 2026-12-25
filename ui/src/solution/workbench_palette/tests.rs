use super::*;
use egui_kittest::{kittest::Queryable, Harness};

fn document(title: &str, detail: &str, key: &str) -> Item {
    Item {
        title: title.into(),
        detail: detail.into(),
        aliases: key.into(),
        action: Action::OpenDocument(key.into()),
        shown: None,
    }
}

#[test]
fn localized_search_ranks_exact_titles_and_keeps_source_keys() {
    let items = [
        document("Druga teza", "SYNAPSE", "synapse/C-017"),
        document("Ścisła teza", "SEED", "seed/C-017"),
        document("Ścisła", "SEED", "seed/C-018"),
        Item {
            title: "Szybki podgląd".into(),
            detail: "Alt+F12".into(),
            aliases: "Quick look".into(),
            action: Action::PeekSelected,
            shown: None,
        },
    ];
    let results = find_items(Mode::Pages, "scisla", items.iter());
    assert_eq!(results[0].action, Action::OpenDocument("seed/C-018".into()));
    assert_eq!(
        find_items(Mode::Pages, "c-017 synapse", items.iter())[0].action,
        Action::OpenDocument("synapse/C-017".into())
    );
    assert_eq!(
        find_items(Mode::Commands, "quick look", items.iter())[0].action,
        Action::PeekSelected
    );
    assert!(find_items(Mode::Commands, "scisla", items.iter()).is_empty());
}

#[test]
fn keyboard_opens_the_exact_document_and_dismissal_restores_focus() {
    let mut h = Harness::builder()
        .with_context_setup(crate::theme::apply)
        .build_ui_state(
            |ui, (palette, dispatched): &mut (Palette, Option<Action>)| {
                let _ = ui.button("Origin");
                let ctx = ui.ctx();
                let action = palette.shortcut(ctx);
                let result = palette.draw(
                    ctx,
                    Lang(false),
                    &[
                        document("C-017", "SEED", "seed/C-017"),
                        document("C-017", "SYNAPSE", "synapse/C-017"),
                    ],
                );
                if let Some(action) = result.or(action) {
                    *dispatched = Some(action);
                }
            },
            (Palette::default(), None),
        );
    h.get_by_label("Origin").focus();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::P);
    h.run();
    assert!(h.get_by_label("Search pages and commands").is_focused());

    h.key_press(Key::ArrowDown);
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(
        h.state().1,
        Some(Action::OpenDocument("synapse/C-017".into()))
    );

    h.key_press_modifiers(CTRL_SHIFT, Key::P);
    h.run();
    assert!(h.get_by_label_contains("Quick look").rect().is_positive());
    assert!(h.query_by_label("Palette · C-017 · SEED").is_none());
    h.key_press(Key::Escape);
    h.run();
    assert!(h.get_by_label("Origin").is_focused());
}

#[test]
fn selected_item_shortcuts_keep_their_distinct_actions() {
    let mut h = Harness::builder().build_ui_state(
        |ui, (palette, dispatched): &mut (Palette, Option<Action>)| {
            if let Some(action) = palette.shortcut(ui.ctx()) {
                *dispatched = Some(action);
            }
        },
        (Palette::default(), None),
    );
    for (modifiers, key, expected) in [
        (Modifiers::ALT, Key::F12, Action::PeekSelected),
        (Modifiers::SHIFT, Key::F12, Action::FindSelected),
        (Modifiers::NONE, Key::F12, Action::OpenSelected),
        (Modifiers::COMMAND, Key::Period, Action::FixSelected),
    ] {
        h.key_press_modifiers(modifiers, key);
        h.run();
        assert_eq!(h.state_mut().1.take(), Some(expected));
    }
}

#[test]
fn a_colon_lists_points_and_nothing_else() {
    let items = [
        document("S013", "SEED", "seed/S013"),
        Item {
            title: "S013".into(),
            detail: "SEED · seed-grid".into(),
            aliases: String::new(),
            action: Action::OpenPoint(Page::Workspace(PageKind::Data, Default::default())),
            shown: None,
        },
    ];
    for (mode, query, found) in [
        (Mode::Points, "", 1),
        (Mode::Points, "s013 seed-grid", 1),
        (Mode::Pages, "s013", 1),
        (Mode::Commands, "s013", 0),
    ] {
        let results = find_items(mode, query, items.iter());
        assert_eq!(results.len(), found, "{mode:?} {query}");
        assert_eq!(
            results.first().map(|item| &item.action),
            (found > 0).then(|| &items[usize::from(mode == Mode::Points)].action)
        );
    }
}

fn command(title: &str, action: Action) -> Item {
    Item {
        title: title.into(),
        detail: String::new(),
        aliases: String::new(),
        action,
        shown: None,
    }
}

#[test]
fn with_nothing_typed_the_commands_stand_in_the_order_of_the_mockup() {
    use LayoutCommand::{Reset, Show, Toggle};
    let claim = serde_json::json!({
        "node": "seed",
        "experiment": "seed-grid",
        "revision": {"alias": "C-017", "revision": 2},
        "contract_stamp": "stamp",
    });
    let compare = Action::OpenProjected(Page::ClaimCompare(
        serde_json::from_value(claim.clone()).unwrap(),
    ));
    let impact = Action::OpenProjected(Page::ClaimImpact(serde_json::from_value(claim).unwrap()));
    // Reset, the window parts and the results have no counterpart in the mockup's list.
    let items = [
        Action::Layout(Reset),
        Action::Layout(Show(Panel::Log)),
        Action::OpenSettings,
        Action::Reload,
        Action::SeenChanges,
        impact.clone(),
        Action::ShowParts,
        compare.clone(),
        Action::Layout(Show(Panel::Problems)),
        Action::Split,
        Action::Layout(Toggle(Place::Right)),
        Action::Layout(Toggle(Place::Bottom)),
        Action::Layout(Toggle(Place::Left)),
        Action::Layout(Show(Panel::Records)),
        Action::Layout(Show(Panel::Review)),
        Action::Layout(Show(Panel::Checks)),
        Action::Layout(Show(Panel::Changes)),
        Action::Layout(Show(Panel::Find)),
        Action::Layout(Show(Panel::Lab)),
        Action::Layout(Show(Panel::Results)),
    ]
    .map(|action| command("Show panel", action));
    let listed: Vec<_> = find_items(Mode::Commands, "", items.iter())
        .into_iter()
        .map(|item| item.action.clone())
        .collect();
    assert_eq!(
        listed,
        [
            Action::Layout(Show(Panel::Lab)),
            Action::Layout(Show(Panel::Find)),
            Action::Layout(Show(Panel::Changes)),
            Action::Layout(Show(Panel::Checks)),
            Action::Layout(Show(Panel::Review)),
            Action::Layout(Show(Panel::Records)),
            Action::Layout(Toggle(Place::Left)),
            Action::Layout(Toggle(Place::Bottom)),
            Action::Layout(Toggle(Place::Right)),
            Action::Split,
            Action::Layout(Show(Panel::Problems)),
            compare,
            impact,
            Action::SeenChanges,
            Action::Reload,
            Action::OpenSettings,
            Action::Layout(Show(Panel::Log)),
            Action::Layout(Reset),
            Action::ShowParts,
            Action::Layout(Show(Panel::Results)),
        ]
    );
}

#[test]
fn a_typed_command_query_is_not_put_in_the_listed_order() {
    let items = [
        command(
            "Show panel · Log",
            Action::Layout(LayoutCommand::Show(Panel::Log)),
        ),
        command(
            "Show panel · Explorer",
            Action::Layout(LayoutCommand::Show(Panel::Lab)),
        ),
        command("Panel", Action::ShowParts),
    ];
    let found: Vec<_> = find_items(Mode::Commands, "panel", items.iter())
        .into_iter()
        .map(|item| item.title.as_str())
        .collect();
    // The exact title first; equal ranks stay as they were given, the log before the explorer.
    assert_eq!(
        found,
        ["Panel", "Show panel · Log", "Show panel · Explorer"]
    );
}
