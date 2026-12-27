//! What the claim page says of real and damaged files, read from the window as the program draws it.
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse::pins::sha256_hex;
use pulse_ui::PulseApp;
use std::{fs, path::Path, time::Duration};

type Window = Harness<'static, PulseApp>;

fn until(h: &mut Window, label: &str) {
    for _ in 0..800 {
        h.step();
        if h.query_all_by_label_contains(label).next().is_some() {
            h.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("\"{label}\" did not appear");
}

/// The claim page of one experiment of the demo, after `change` has edited a copy of its files.
fn claim(experiment: &str, change: impl FnOnce(&Path, &mut serde_json::Value)) -> Window {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let temp = tempfile::tempdir().unwrap().keep();
    for (folder, files) in [
        ("seed", &["manifest.json", "seed.csv", "history.json"][..]),
        ("synapse", &["manifest.json", "synapse.csv"][..]),
    ] {
        fs::create_dir_all(temp.join(folder)).unwrap();
        for file in files {
            let from = root.join("fixtures").join(folder).join(file);
            fs::copy(from, temp.join(folder).join(file)).unwrap();
        }
    }
    let mut solution: serde_json::Value = serde_json::from_slice(
        &fs::read(root.join("docs/examples/experiments/history.solution.json")).unwrap(),
    )
    .unwrap();
    solution["experiments"]
        .as_array_mut()
        .unwrap()
        .retain(|e| e["id"] == experiment);
    change(&temp, &mut solution);
    let file = temp.join("review.solution.json");
    fs::write(&file, serde_json::to_vec(&solution).unwrap()).unwrap();
    let map = temp.join("local.json");
    let mapping = serde_json::json!({
        "seed-data": {"provider": "folder", "path": temp.join("seed")},
        "synapse-data": {"provider": "folder", "path": temp.join("synapse")},
    });
    fs::write(&map, mapping.to_string()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&file, &map);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 2600.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    until(&mut h, "Palette");
    h.key_press_modifiers(Modifiers::COMMAND, Key::P);
    h.run();
    h.event(egui::Event::Text("C-017".into()));
    h.run();
    h.key_press(Key::Enter);
    until(&mut h, "Claim tab · C-017@2");
    until(&mut h, "Summary.");
    h
}

fn said(h: &Window, part: &str) -> Vec<(Role, String)> {
    h.query_all_by_label_contains(part)
        .map(|node| {
            let node = node.accesskit_node();
            let words = node.label().or_else(|| node.value()).unwrap_or_default();
            (node.role(), words)
        })
        .collect()
}

fn rewrite_history(temp: &Path, solution: &mut serde_json::Value, from: &str, to: &str) {
    let path = temp.join("seed/history.json");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(from));
    let text = text.replace(from, to);
    fs::write(&path, &text).unwrap();
    solution["experiments"][0]["history"]["sha256"] = sha256_hex(text.as_bytes()).into();
}

#[test]
fn coverage_that_pulse_counts_is_not_marked_as_only_described() {
    let h = claim("seed-grid", |_, _| {});
    let found = said(&h, "grid points.");
    assert!(
        found
            .iter()
            .all(|(_, words)| !words.contains("grid points. [b]")),
        "note b says PULSE did not check these: {found:#?}"
    );
}

#[test]
fn the_table_of_computed_numbers_is_not_marked_as_only_described() {
    let h = claim("seed-grid", |_, _| {});
    let found = said(&h, "Table 1.");
    assert!(!found.is_empty());
    assert!(found.iter().all(|(_, w)| !w.contains("[b]")), "{found:#?}");
}

#[test]
fn a_point_well_within_a_budget_is_not_the_largest_difference() {
    // Every workload is under its budget; the one furthest under it is 4 ms under.
    let h = claim("synapse-budget", |temp, _| {
        let path = temp.join("synapse/synapse.csv");
        let text = fs::read_to_string(&path).unwrap();
        let changed = text.replace("large,16,12", "large,8,12");
        assert_ne!(text, changed);
        fs::write(&path, &changed).unwrap();
        let path = temp.join("synapse/manifest.json");
        let manifest = fs::read_to_string(&path).unwrap();
        let manifest = manifest.replace(
            &sha256_hex(text.as_bytes()),
            &sha256_hex(changed.as_bytes()),
        );
        fs::write(&path, manifest).unwrap();
    });
    assert!(!said(&h, "PULSE finds no point").is_empty());
    let cells = said(&h, " ms");
    assert!(cells.iter().any(|(_, w)| w == "-1 ms"), "{cells:#?}");
    assert!(
        cells.iter().all(|(_, w)| w != "4 ms" && w != "+4 ms"),
        "reads as 4 ms over a limit of 0 ms: {cells:#?}"
    );
}

#[test]
fn a_point_over_its_budget_is_shown_with_its_sign() {
    // The examples as they are: the large workload takes 4 ms more than its budget.
    let h = claim("synapse-budget", |_, _| {});
    let cells = said(&h, " ms");
    assert!(
        cells.iter().any(|(_, w)| w.starts_with("+4 ms")),
        "{cells:#?}"
    );
    assert!(!said(&h, "Highest latency minus budget").is_empty());
}

#[test]
fn an_unreadable_history_is_not_reported_as_nothing_written_down() {
    let h = claim("seed-grid", |_, solution| {
        solution["experiments"][0]["history"]["sha256"] = "0".repeat(64).into();
    });
    assert!(!said(&h, "could not be read").is_empty());
    let status = said(&h, "No status written down");
    let rows = said(&h, "No result written down");
    assert!(
        status.is_empty() && rows.is_empty(),
        "{status:#?} {rows:#?}"
    );
}

#[test]
fn a_scope_that_ends_in_a_full_stop_is_not_given_a_second_one() {
    let h = claim("seed-grid", |temp, solution| {
        let from = "\"entire restricted interval\"";
        rewrite_history(temp, solution, from, "\"entire restricted interval.\"");
    });
    let mut bad = said(&h, "interval..");
    bad.extend(said(&h, "interval.,"));
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn a_row_that_opens_nothing_is_not_a_link() {
    let h = claim("synapse-budget", |_, _| {});
    assert!(!said(&h, "View all").is_empty());
    let links: Vec<_> = said(&h, "View all")
        .into_iter()
        .filter(|(role, _)| *role == Role::Link)
        .collect();
    assert!(links.is_empty(), "a link that does nothing: {links:#?}");
}

/// The name of a link stays the code; what the record is stands in its description, which a screen
/// reader says after the name and the pointer shows as a hint.
#[test]
fn the_links_of_records_say_what_the_record_is() {
    let h = claim("seed-grid", |_, _| {});
    let links: Vec<_> = h
        .query_all_by_role_and_label(Role::Link, "F-057")
        .map(|node| node.accesskit_node().description())
        .collect();
    assert!(!links.is_empty());
    for description in links {
        assert_eq!(
            description.as_deref(),
            Some("Result, disagrees with the claim")
        );
    }
}

#[test]
fn a_claim_no_result_supports_is_not_headed_supported_by_results() {
    let h = claim("seed-grid", |temp, solution| {
        let last = "\"Contested\", \"Additional midpoint";
        rewrite_history(temp, solution, last, "\"Supported\", \"Additional midpoint");
        let from = "[\"F-042\",\"supports\",\"C-017@2\",\"sampled subset only\"],";
        rewrite_history(temp, solution, from, "");
        let from = "[\"F-057\",\"challenges\",\"C-017@2\",\"S013\"],";
        rewrite_history(temp, solution, from, "");
    });
    let mut none = said(&h, "No result supports this version.");
    none.extend(said(&h, "No findings linked to this revision."));
    assert!(!none.is_empty());
    let head = said(&h, "Supported by results");
    assert!(head.is_empty(), "{head:#?} above {none:#?}");
}
