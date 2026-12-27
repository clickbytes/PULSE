use super::*;
use egui_kittest::{kittest::Queryable, Harness};

fn drawn(ui: &mut Ui, picked: &mut Option<usize>) {
    let xs = [0.0, 1.0, 2.0];
    let values = [0.1, 0.3, f64::NAN];
    let series = [Series {
        name: "a very long name of a series that does not fit",
        values: &values,
    }];
    let limits = [(0.2, "0.2%".to_owned())];
    let found = plot(
        ui,
        &Plot {
            name: "Signed values",
            xs: &xs,
            ticks: &[],
            bounds: None,
            series: &series,
            limits: &limits,
            over: &[false, true, false],
            chosen: Some(1),
        },
    );
    *picked = found.picked.or(*picked);
}

#[test]
fn a_click_picks_the_nearest_x_and_the_drawing_keeps_its_shape() {
    let mut h = Harness::builder()
        .with_context_setup(theme::apply)
        .with_size(egui::vec2(400., 400.))
        .build_ui_state(drawn, None);
    h.run();
    let rect = h.get_by_label("Signed values").rect();
    assert!((rect.width() / rect.height() - VIEW.x / VIEW.y).abs() < 0.01);
    let at = egui::pos2(rect.left() + rect.width() * 0.52, rect.center().y);
    h.event(egui::Event::PointerMoved(at));
    h.step();
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    assert_eq!(*h.state(), Some(1));
}

#[test]
fn an_empty_drawing_does_not_panic() {
    let mut h = Harness::builder()
        .with_context_setup(theme::apply)
        .with_size(egui::vec2(200., 200.))
        .build_ui(|ui| {
            plot(
                ui,
                &Plot {
                    name: "Empty",
                    xs: &[],
                    ticks: &[],
                    bounds: None,
                    series: &[],
                    limits: &[],
                    over: &[],
                    chosen: None,
                },
            );
        });
    h.run();
    h.get_by_label("Empty");
}

const DOCUMENT_XS: [f64; 5] = [-0.02, -0.01, 0.0, 0.01, 0.02];
const FINE: [f64; 5] = [0.1, 0.2, 0.0, -0.1, 0.34];
const COARSE: [f64; 5] = [0.1, f64::NAN, 0.0, f64::NAN, 0.16];

fn of_a_document<'a>(series: &'a [Series<'a>], limits: &'a [(f64, String)]) -> Plot<'a> {
    Plot {
        name: "Difference",
        xs: &DOCUMENT_XS,
        ticks: &[],
        bounds: None,
        series,
        limits,
        over: &[false; 5],
        chosen: None,
    }
}

#[test]
fn the_plot_of_a_document_is_drawn_in_points_with_letters_of_one_size() {
    for theme in [theme::Theme::default(), theme::readable()] {
        theme::with_local(theme, || {
            for width in [220.0, 300.0, 900.0] {
                let seen = std::cell::Cell::new(None);
                let h = super::super::common::window(width, |ui| {
                    let series = [
                        Series {
                            name: "Fine grid, 17 points",
                            values: &FINE,
                        },
                        Series {
                            name: "Coarse grid, 9 points",
                            values: &COARSE,
                        },
                    ];
                    let limits = [(0.2, "0.2%".to_owned())];
                    let drawn = of_a_document(&series, &limits);
                    bare(ui, &drawn);
                    let room = ui.max_rect().width();
                    let (entries, rows) = figure::legend(ui, &series, room);
                    let right = entries
                        .iter()
                        .map(|(galley, at)| at.x + galley.size().x)
                        .fold(0.0, f32::max);
                    let whole = entries.iter().all(|(galley, _)| !galley.elided);
                    seen.set(Some((rows, right <= room, whole)));
                });
                let rect = h.get_by_label("Difference").rect();
                let (rows, inside, whole) = seen.get().unwrap();
                // As wide as its room and as high as it is, whatever the width.
                assert!((rect.width() - (width - 16.0)).abs() < 1.0, "{rect:?}");
                assert!(rect.height() >= figure::HEIGHT, "{rect:?}");
                // The legend stands side by side where its words fit.
                assert_eq!(rows == 1, width > 250.0, "{width}");
                assert!(inside && whole, "{width}");
                let letters = h
                    .output()
                    .shapes
                    .iter()
                    .filter_map(|clipped| match &clipped.shape {
                        Shape::Text(text) => Some(text.galley.job.sections[0].format.font_id.size),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                assert!(letters.len() > 6, "{letters:?}");
                assert!(
                    letters.iter().all(|size| *size == figure::TEXT),
                    "{letters:?}"
                );
            }
        });
    }
}

#[test]
fn the_second_series_of_a_document_is_told_without_colour() {
    let h = super::super::common::window(600.0, |ui| {
        let series = [
            Series {
                name: "Fine",
                values: &FINE,
            },
            Series {
                name: "Coarse",
                values: &COARSE,
            },
        ];
        bare(ui, &of_a_document(&series, &[]));
    });
    let shapes = &h.output().shapes;
    let rings = shapes
        .iter()
        .filter(|c| matches!(&c.shape, Shape::Circle(c) if c.fill == Color32::TRANSPARENT))
        .count();
    let dots = shapes
        .iter()
        .filter(|c| matches!(&c.shape, Shape::Circle(c) if c.fill != Color32::TRANSPARENT))
        .count();
    let dashes = shapes
        .iter()
        .filter(|c| matches!(c.shape, Shape::LineSegment { .. }))
        .count();
    assert_eq!((dots, rings), (5, 3));
    assert!(dashes > 5, "{dashes}");
}

#[test]
fn each_point_of_a_document_is_clicked_on_the_least_target_around_it() {
    for theme in [theme::Theme::default(), theme::readable()] {
        theme::with_local(theme, || {
            let half = theme::with(|t| t.controls.target) / 2.0 - 1.0;
            let mut places = Vec::new();
            super::super::common::window(300.0, |ui| {
                let drawn = of_a_document(&[], &[]);
                let frame = Rect::from_min_size(
                    ui.cursor().min,
                    egui::vec2(ui.available_width(), figure::HEIGHT),
                );
                let axes = figure::Axes::new(ui, &drawn, frame);
                places.clear();
                for (i, x) in DOCUMENT_XS.iter().enumerate() {
                    for side in [-half, half] {
                        let at = egui::pos2(axes.x(*x) + side, frame.center().y);
                        places.push((i, axes.nearest(&DOCUMENT_XS, at), at.x, frame));
                    }
                }
            });
            for (point, found, x, frame) in places {
                assert_eq!(found, Some(point));
                assert!(frame.x_range().contains(x), "{x} in {frame:?}");
            }
        });
    }
}

#[test]
fn the_numbers_of_an_axis_are_round() {
    let ticks = figure::round_ticks(-0.4, 0.4);
    assert_eq!(ticks.len(), 5, "{ticks:?}");
    assert!(
        (ticks[0] + 0.4).abs() < 1e-9 && ticks[2].abs() < 1e-9,
        "{ticks:?}"
    );
    assert!(figure::round_ticks(1.0, 1.0).is_empty());
}

fn keyboard(xs: &'static [f64]) -> Harness<'static, Vec<usize>> {
    let mut frames = 0;
    let mut h = Harness::builder()
        .with_size(egui::vec2(600.0, 500.0))
        .build_ui_state(
            move |ui, picked: &mut Vec<usize>| {
                theme::apply(ui.ctx());
                frames += 1;
                if frames < 2 {
                    ui.ctx().request_repaint();
                    return;
                }
                let series = [Series {
                    name: "Fine",
                    values: &[0.1, -0.3, 0.34],
                }];
                let limits = [(0.2, "0.2%".to_owned()), (-0.2, "-0.2%".to_owned())];
                let found = bare(
                    ui,
                    &Plot {
                        name: "Difference",
                        xs,
                        ticks: &[],
                        bounds: None,
                        series: &series,
                        limits: &limits,
                        over: &[false, true, true],
                        chosen: None,
                    },
                );
                picked.extend(found.picked);
            },
            Vec::new(),
        );
    h.run();
    h
}

#[test]
fn a_drawing_says_its_values_and_the_arrows_read_each_point() {
    use eframe::egui::{accesskit::Role, Key};
    use egui_kittest::kittest::NodeT;
    let mut h = keyboard(&[0.0, 1.0, 2.0]);
    let drawing = h.get_by_role_and_label(Role::Slider, "Difference");
    assert_eq!(
        drawing.accesskit_node().description().as_deref(),
        Some(
            "n = 3 · x: 0 … 2 · Fine: -0.3 … 0.34 · \
             x = 1: -0.3 < -0.2% · x = 2: 0.34 > 0.2%"
        )
    );
    h.key_press(Key::Tab);
    h.run();
    for (key, said) in [
        (Key::ArrowRight, "x = 0 · Fine: 0.1"),
        (Key::ArrowRight, "x = 1 · Fine: -0.3 < -0.2%"),
        (Key::End, "x = 2 · Fine: 0.34 > 0.2%"),
        (Key::ArrowRight, "x = 2 · Fine: 0.34 > 0.2%"),
        (Key::ArrowLeft, "x = 1 · Fine: -0.3 < -0.2%"),
        (Key::Home, "x = 0 · Fine: 0.1"),
    ] {
        h.key_press(key);
        h.run();
        let drawing = h.get_by_role_and_label(Role::Slider, "Difference");
        assert!(drawing.accesskit_node().is_focused(), "{key:?}");
        assert_eq!(drawing.accesskit_node().value().as_deref(), Some(said));
    }
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state(), &[0]);
}

#[test]
fn a_drawing_without_points_takes_no_tab_stop() {
    use eframe::egui::{accesskit::Role, Key};
    use egui_kittest::kittest::NodeT;
    let mut h = keyboard(&[]);
    h.key_press(Key::Tab);
    h.run();
    let drawing = h.get_by_role_and_label(Role::Slider, "Difference");
    assert!(!drawing.accesskit_node().is_focused());
}

#[test]
fn a_name_in_the_legend_is_cut_only_when_it_does_not_fit_and_hover_gives_it_whole() {
    const NAME: &str = "Coarse grid of the second replication, held out, new solver";
    for (width, cut) in [(900.0, false), (240.0, true)] {
        let elided = std::cell::Cell::new(false);
        // Higher than the drawing, so that the pointer can stand on the legend.
        let builder = Harness::builder().with_size(egui::vec2(width, 500.0));
        let mut h = builder.with_context_setup(theme::apply).build_ui(|ui| {
            let series = [Series {
                name: NAME,
                values: &FINE,
            }];
            let room = ui.available_width();
            let (entries, _) = figure::legend(ui, &series, room);
            elided.set(entries[0].0.elided);
            bare(ui, &of_a_document(&series, &[]));
        });
        h.run();
        assert_eq!(elided.get(), cut, "{width}");
        let area = h.get_by_label("Difference").rect();
        let legend = egui::pos2(area.left() + 40.0, area.top() + figure::LEGEND_Y);
        h.hover_at(legend);
        for _ in 0..12 {
            h.step();
        }
        assert_eq!(h.query_by_label(NAME).is_some(), cut, "{width}");
    }
}

/// Markers that would cover one another are painted once, so a frame does not cost more for every
/// sample of a large data set; a point over the limit is not hidden behind one within it.
#[test]
fn a_dense_plot_paints_no_marker_on_top_of_the_one_before_it() {
    fn painted(n: usize) -> usize {
        let xs: Vec<f64> = (0..n).map(|i| i as f64 / n as f64).collect();
        let values = vec![0.1; n];
        let over: Vec<bool> = (0..n).map(|i| i == n / 2).collect();
        let mut h = Harness::builder()
            .with_context_setup(theme::apply)
            .with_size(egui::vec2(600., 500.))
            .build_ui(move |ui| {
                let series = [Series {
                    name: "View",
                    values: &values,
                }];
                bare(
                    ui,
                    &Plot {
                        name: "Dense",
                        xs: &xs,
                        ticks: &[],
                        bounds: None,
                        series: &series,
                        limits: &[],
                        over: &over,
                        chosen: None,
                    },
                );
            });
        h.run();
        let rose = theme::ROSE();
        let circles: Vec<_> = h
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                Shape::Circle(circle) => Some(circle.fill),
                _ => None,
            })
            .collect();
        assert_eq!(circles.iter().filter(|fill| **fill == rose).count(), 1);
        circles.len()
    }
    let (many, more) = (painted(5_000), painted(20_000));
    assert!(many < 700 && more < 700, "{many} {more}");
}
