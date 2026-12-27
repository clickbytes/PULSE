//! Pictures of the workbench in the profile `readable` (`ui/themes/readable.json`):
//! `--features snapshots`. `UPDATE_SNAPSHOTS=1` writes new images.
#![cfg(feature = "snapshots")]
use eframe::egui::{self, Key, Modifiers};
use pulse_ui::theme::{self, Theme};
// The steps to a state are those of the other pictures; only some are needed here.
#[allow(dead_code)]
mod workbench_pictures;
use workbench_pictures::*;

const LARGE: egui::Vec2 = egui::vec2(1920., 1020.);

/// The theme is one for the whole program, so every test of this file sets the same one.
fn use_readable() {
    let profile = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("themes/readable.json");
    let text = std::fs::read_to_string(profile).unwrap();
    theme::set(Theme::from_json(&text).unwrap());
}

/// The start page, opened from the lab a person works on.
fn start_at(size: egui::Vec2) {
    use_readable();
    let mut h = open(&demo_mapping(), size, "Open lab overview");
    click(&mut h, "Open start page");
    expect(&mut h, "Since you last looked");
    // The menu the page was opened from stays over it.
    press(&mut h, Modifiers::NONE, Key::Escape);
    capture_workbench(&mut h, &format!("readable_start_{}", size.x));
}

fn claim_at(size: egui::Vec2) {
    use_readable();
    let mut h = open(&demo_mapping(), size, "Open lab overview");
    seed_claim(&h).focus();
    h.run();
    press(&mut h, Modifiers::NONE, Key::Enter);
    expect(&mut h, "Claim tab · C-017@2");
    capture_workbench(&mut h, &format!("readable_claim_{}", size.x));
}

#[test]
fn readable_start() {
    start_at(WIDE);
}

#[test]
fn readable_start_large() {
    start_at(LARGE);
}

#[test]
fn readable_claim() {
    claim_at(WIDE);
}

#[test]
fn readable_claim_large() {
    claim_at(LARGE);
}
