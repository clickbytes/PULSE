//! The page of claim C-017 put together from the parts, with the texts of the mockup's
//! `content/project/article.json`, `claim.json`, `scan.json` and `words/en.json`. Only for tests.
use super::super::plot::bare;
use super::super::table::{Cell, Column};
use super::*;

const fn link(label: &'static str, about: &'static str) -> Piece<'static> {
    Piece::Reference {
        label,
        target: label,
        hover: about,
    }
}

const F057: &str =
    "Result, fine grid: point S013 at 0.34% against the limit of 0.2%. Only described.";
const F042: &str =
    "Result, coarse grid: all 9 points within the limit, largest difference 0.16%. Only described.";
const D031: &str = "Data set: the file seed.csv, 17 points of made-up test data.";

const SUMMARY: &[Piece<'static>] = &[
    Piece::Strong("Summary."),
    Piece::Text(
        " The claim is that for every s from −0.02 to 0.02, the measured value differs from exp(s) by at most 0.2%.",
    ),
    Piece::Note("a"),
    Piece::Text(" Result "),
    link("F-057", F057),
    Piece::Text(
        " found point S013 over the limit (0.34% against 0.2%). The only supporting result, ",
    ),
    link("F-042", F042),
    Piece::Text(", uses 9 of those 17 points, so the two are not added up. "),
    Piece::Strong("Nobody has written down a judgement of version 2."),
];
const EXACT: &str = "The exact words are: “For |s| <= 0.02 absolute relative error against exp(s) is at most 0.2%.” This is a statement about the whole range, not only about the points measured.";
const NARROWED: &str = "Version 2 applies to the whole range since step R-023. The claim was narrowed after a wider scan reported a violation at step R-019. The data of that scan are missing.";
const METHOD: &str = "At each point, the measured value is compared with exp(s), and the size of the difference is compared with the limit of 0.2%:";
const TIMING: &str = "A limit was written down at step R-009, before the first comparison at step R-014. No assumptions are written down for version 2.";
const SHARED: &str = "Result F-042 uses 9 of the 17 points of F-057, so they are not separate confirmations. They are listed side by side and not added up.";
const LIMITS: &[Piece<'static>] = &[
    Piece::Text("The points in "),
    link("D-031", D031),
    Piece::Text(
        " are made up. No measurement uncertainty and no separate source of data are written down.",
    ),
];
const LATE: &[Piece<'static>] = &[
    Piece::Text("The history file records the claim as supported at step R-031. Result "),
    link("F-057", F057),
    Piece::Text(" came later, at step R-041."),
];
pub(super) const RESIDUALS: [f64; 17] = [
    -0.16, -0.13, -0.09, -0.065, -0.04, 0.02, 0.055, 0.02, 0.0, 0.03, 0.07, 0.095, 0.13, 0.34,
    0.15, 0.11, 0.08,
];

pub(in crate::solution) fn claim(ui: &mut Ui, style: Style) {
    let text = style.text();
    let body = |ui: &mut Ui| {
        let head = Title {
            caption: "Claim C-017 · version 2 · current since step R-023",
            after: None,
            title: "Follows exp(s) within 0.2%",
            state: Some(State {
                words: "Challenged: a result disagrees",
                ink: Ink::Rose,
                sign: Sign::Warning,
                note: None,
            }),
        };
        title(ui, &style, &head, |ui| {
            button(ui, "Judge", ButtonStyle::Primary);
            button(ui, "More", ButtonStyle::Outline);
        });
        beside_level(ui);
        paragraph(ui, SUMMARY, &text);
        section(ui, &style, "1", "What it says", |ui| {
            paragraph(ui, &[Piece::Text(EXACT)], &text);
            paragraph(ui, &[Piece::Text(NARROWED)], &text);
        });
        section(ui, &style, "2", "How it is tested", |ui| {
            paragraph(ui, &[Piece::Text(METHOD)], &text);
            equation(ui, &style, "100 × (measured / exp(s) − 1)", "1");
            paragraph(ui, &[Piece::Text(TIMING)], &text);
        });
        section(ui, &style, "3", "For and against", |ui| {
            results(ui, &style);
            drawing(ui, &style);
            paragraph(ui, &[Piece::Text(SHARED)], &text);
        });
        section(ui, &style, "4", "Limits", |ui| {
            paragraph(ui, LIMITS, &text);
            paragraph(ui, LATE, &text);
        });
    };
    document_with_end(ui, &style, body, |ui, end| {
        section(ui, end, "", "References", |ui| {
            references(ui, end, &list());
        });
        notes(
            ui,
            end,
            &[
                Note {
                    mark: "a",
                    words: "A reading in plain words, written for this mockup. The exact words of the claim are in section 1.",
                },
                Note {
                    mark: "b",
                    words: "Only described in the history file. PULSE has not run it.",
                },
            ],
        );
    });
}

fn list() -> [Reference<'static>; 4] {
    let item = |code, name, about| Reference {
        hover: "",
        code,
        name,
        about,
        target: code,
    };
    [
        item(
            "F-042",
            "Result, coarse grid.",
            "All 9 points within the limit.",
        ),
        item(
            "F-057",
            "Result, fine grid.",
            "One of 17 points over the limit.",
        ),
        item(
            "D-031",
            "Data set seed.csv.",
            "17 points of made-up test data.",
        ),
        item(
            "H-03",
            "Hypothesis.",
            "The claim tests it, but no file explains what it is.",
        ),
    ]
}

fn results(ui: &mut Ui, style: &Style) {
    let column = |title, right| Column { title, right };
    let columns = [
        column("Result", false),
        column("Points", true),
        column("Largest difference", true),
        column("Limit", true),
        column("Effect", false),
    ];
    let cell = |words| Cell {
        words,
        ink: None,
        sign: None,
    };
    let says = |words, ink| Cell {
        words,
        ink: Some(ink),
        sign: None,
    };
    let rows = [
        vec![
            cell("F-042 Coarse grid"),
            cell("9 of 17"),
            cell("0.16%"),
            cell("0.2%"),
            says("supports", Ink::Green),
        ],
        vec![
            cell("F-057 Fine grid"),
            cell("17 of 17"),
            cell("0.34% at S013"),
            cell("0.2%"),
            says("disagrees", Ink::Rose),
        ],
    ];
    let head = Figure {
        label: "Table 1.",
        caption: "Results that bear on version 2 of the claim.",
        note: Some("b"),
        place: Caption::Above,
    };
    figure(ui, style, &head, |ui| {
        table(ui, style, &columns, &rows);
    });
}

fn drawing(ui: &mut Ui, style: &Style) {
    let xs: Vec<f64> = (0..17).map(|i| -0.02 + 0.0025 * i as f64).collect();
    let coarse: Vec<f64> = RESIDUALS
        .iter()
        .enumerate()
        .map(|(i, v)| if i % 2 == 0 { *v } else { f64::NAN })
        .collect();
    let caption = Figure {
        label: "Figure 1.",
        caption: "Point S013 is over the limit. Difference from exp(s) in %, at each of the 17 points of s; dashed lines: the limit ±0.2%. Data: D-031.",
        note: None,
        place: Caption::Below,
    };
    let over: Vec<bool> = RESIDUALS.iter().map(|v| v.abs() > 0.2).collect();
    figure(ui, style, &caption, |ui| {
        bare(
            ui,
            &Plot {
                name: "Difference from exp(s) at each point",
                xs: &xs,
                ticks: &[],
                // The part adds 12% of room on both sides: this makes the axis end at 0.4.
                bounds: Some((-0.4 / 1.24, 0.4 / 1.24)),
                series: &[
                    Series {
                        name: "Fine grid, 17 points",
                        values: &RESIDUALS,
                    },
                    Series {
                        name: "Coarse grid, 9 points",
                        values: &coarse,
                    },
                ],
                limits: &[(-0.2, "-0.2%".into()), (0.2, "0.2%".into())],
                over: &over,
                chosen: None,
            },
        );
    });
}
