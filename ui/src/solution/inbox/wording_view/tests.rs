use super::*;
use egui_kittest::{kittest::Queryable, Harness};
use pulse::verification::FrozenInput;

fn wording(statement: String, scope: ScopeWording, hash: &str) -> ClaimWording {
    ClaimWording {
        statement,
        scope,
        source: FrozenInput {
            repository: "papers".into(),
            path: "claims/C-0013.md".into(),
            revision: format!("sha256:{hash}"),
            hash: hash.into(),
            bytes: 580,
        },
        claim_revision: None,
    }
}

fn window(
    width: f32,
    l: Lang,
    assessed: ClaimWording,
    selected: ClaimWording,
    reused_claim_revision: bool,
) -> Harness<'static, ClaimComparison> {
    Harness::builder()
        .with_size(egui::vec2(width, 850.))
        .with_context_setup(theme::apply)
        .with_accessibility_check(true)
        .build_ui_state(
            move |ui, value| {
                egui::ScrollArea::vertical().show(ui, |ui| show(ui, l, value));
            },
            ClaimComparison {
                session: "selected-local-session".into(),
                manifest_hash: "selected-manifest-hash".into(),
                selected,
                assessed,
                reused_claim_revision,
            },
        )
}

fn press(h: &mut Harness<'_, ClaimComparison>, caption: &str) {
    h.get_by_label(caption).focus();
    h.run();
    assert!(h.get_by_label(caption).is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
}

#[test]
fn narrow_english_stacks_claims_and_expands_only_the_focused_exact_section() {
    let statement = format!("{} Frozen tail.", "Reviewed wording ".repeat(18));
    let scope = format!("{} Peer scope tail.", "Chosen peer limit ".repeat(18));
    let mut h = window(
        440.,
        Lang(false),
        wording(statement.clone(), ScopeWording::Unavailable, "assessed-sha"),
        wording(
            "A peer statement.".into(),
            ScopeWording::Explicit(scope.clone()),
            "peer-sha",
        ),
        false,
    );
    let reviewed = h.get_by_label("Reviewed claim").rect();
    let peer = h.get_by_label("Selected comparison claim").rect();
    assert!(reviewed.max.y < peer.min.y);
    h.get_by_label("The exact source for this Scope is unavailable.");
    h.get_by_label("Explicit Scope section from the exact source above.");
    h.get_by_label("Frozen statement");
    h.get_by_label("Statement from selected snapshot");
    assert!(h.query_by_label(&statement).is_none());
    assert!(h.query_by_label(&scope).is_none());

    press(&mut h, "Show full reviewed statement");
    h.get_by_label(&statement);
    assert!(h.query_by_label(&scope).is_none());
    assert!(h.get_by_label("Hide full reviewed statement").is_focused());

    press(&mut h, "Show full selected scope");
    h.get_by_label(&scope);
    let focus = h.get_by_label("Hide full selected scope");
    assert!(focus.is_focused());
    assert!(focus.rect().max.x <= 440.);
}

#[test]
fn wide_polish_distinguishes_unrepresented_absent_and_ambiguous_scope() {
    let mut h = window(
        1170.,
        Lang(true),
        wording(
            "Utrwalone brzmienie.".into(),
            ScopeWording::NotRepresented,
            "assessed-sha",
        ),
        wording(
            "Wybrane brzmienie.".into(),
            ScopeWording::NotRepresented,
            "peer-sha",
        ),
        true,
    );
    h.state_mut().assessed.claim_revision = Some(3);
    h.state_mut().selected.claim_revision = Some(3);
    h.run();
    let a = h.get_by_label("Oceniona teza").rect();
    let b = h.get_by_label("Wybrana teza do porównania").rect();
    assert!(a.max.x < b.min.x);
    assert!((a.min.y - b.min.y).abs() < 1.);
    h.get_by_label("Brzmienie tezy różni się mimo tego samego numeru rewizji.");
    assert_eq!(h.query_all_by_label("Rewizja tezy · 3").count(), 2);
    assert_eq!(
        h.query_all_by_label("Schemat eksperymentu nie zawiera pola zakresu tezy.")
            .count(),
        2
    );

    let value = h.state_mut();
    value.assessed.scope = ScopeWording::Absent;
    value.selected.scope = ScopeWording::Ambiguous;
    h.run();
    h.get_by_label("Dokument w tej wersji nie zawiera sekcji zakresu.");
    h.get_by_label("Sekcja zakresu w tej wersji dokumentu jest niejednoznaczna.");
}
