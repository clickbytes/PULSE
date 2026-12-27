//! Running text of the claim page: sentences with the records they name as links in them.
use super::*;
use crate::solution::look::{
    document::Style,
    paragraph::{linked, Piece},
};

/// What a link of the page leads to; the caller opens it and hangs its card on it.
pub(super) type Links = Vec<(TreeTarget, egui::Response)>;

/// The targets of the links as words, which is what a paragraph gives back.
pub(super) fn finding(code: &str) -> String {
    format!("f:{code}")
}
pub(super) fn document(key: &str) -> String {
    format!("r:{key}")
}
pub(super) const DATA: &str = "data";

/// What the record a link names is to the claim.
pub(super) fn hint(l: Lang, s: &Summary, words: &str) -> String {
    match words.split_once(':') {
        Some(("f", code)) => {
            let role = s
                .findings
                .iter()
                .find(|finding| finding.relation.finding == code)
                .map(|finding| finding.relation.role.as_str());
            let says = match role {
                Some("supports") => l.t("Result, supports the claim", "Wynik, wspiera tezę"),
                Some("challenges") => l.t(
                    "Result, disagrees with the claim",
                    "Wynik, nie zgadza się z tezą",
                ),
                _ => l.t("Result", "Wynik"),
            };
            says.to_owned()
        }
        Some(("r", record)) => {
            let id = record.rsplit('/').next().unwrap_or(record);
            match s
                .tests
                .iter()
                .any(|(target, _, _)| id.starts_with(target.as_str()))
            {
                true => l.t("Record, the claim tests it", "Zapis, teza go sprawdza"),
                false => l.t("Record of this project", "Zapis tego projektu"),
            }
            .to_owned()
        }
        _ => l.t("Data set of the claim", "Zbiór danych tezy").to_owned(),
    }
}

pub(super) fn target(key: &ClaimKey, s: &Summary, words: &str) -> TreeTarget {
    match words.split_once(':') {
        Some(("f", code)) => TreeTarget::Finding(key.clone(), code.to_owned()),
        Some(("r", record)) => TreeTarget::Document(record.to_owned()),
        _ => TreeTarget::Dataset(s.experiment.clone()),
    }
}

enum Part {
    Strong(String),
    Words(String),
    Link(String, String),
    Note(&'static str),
}

/// One paragraph in the making.
#[derive(Default)]
pub(super) struct Text(Vec<Part>);

/// The note that says PULSE worked it out, and the one that says the history file does.
pub(super) const CALCULATED: &str = "a";
pub(super) const DESCRIBED: &str = "b";

impl Text {
    pub fn new() -> Self {
        Self::default()
    }

    /// A sentence after what is there, with a space between.
    pub fn say(mut self, words: impl Into<String>) -> Self {
        self.space();
        self.0.push(Part::Words(words.into()));
        self
    }

    /// Words that touch what is before them, such as a comma after a link.
    pub fn join(mut self, words: impl Into<String>) -> Self {
        self.0.push(Part::Words(words.into()));
        self
    }

    pub fn lead(mut self, words: impl Into<String>) -> Self {
        self.0.push(Part::Strong(words.into()));
        self
    }

    pub fn link(mut self, code: impl Into<String>, to: impl Into<String>) -> Self {
        self.space();
        self.0.push(Part::Link(code.into(), to.into()));
        self
    }

    /// `codes` as links with commas between and a full stop after them.
    pub fn list(mut self, codes: &[&str]) -> Self {
        for (at, code) in codes.iter().enumerate() {
            if at > 0 {
                self = self.join(",");
            }
            self = self.link(*code, finding(code));
        }
        self.join(".")
    }

    pub fn note(mut self, mark: &'static str) -> Self {
        self.0.push(Part::Note(mark));
        self
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The paragraph as it reads, without the marks of the notes.
    #[cfg(test)]
    pub fn words(&self) -> String {
        self.0
            .iter()
            .map(|part| match part {
                Part::Strong(words) | Part::Words(words) | Part::Link(words, _) => words.as_str(),
                Part::Note(_) => "",
            })
            .collect()
    }

    fn space(&mut self) {
        if !self.0.is_empty() {
            self.0.push(Part::Words(" ".into()));
        }
    }

    pub fn draw(
        &self,
        ui: &mut Ui,
        style: &Style,
        l: Lang,
        key: &ClaimKey,
        s: &Summary,
        links: &mut Links,
    ) {
        let hints: Vec<_> = self
            .0
            .iter()
            .map(|part| match part {
                Part::Link(_, to) => hint(l, s, to),
                _ => String::new(),
            })
            .collect();
        let pieces: Vec<_> = self
            .0
            .iter()
            .zip(&hints)
            .map(|(part, hint)| match part {
                Part::Strong(words) => Piece::Strong(words),
                Part::Words(words) => Piece::Text(words),
                Part::Link(label, to) => Piece::Reference {
                    label,
                    target: to,
                    hover: hint,
                },
                Part::Note(mark) => Piece::Note(mark),
            })
            .collect();
        for (to, response) in linked(ui, &pieces, &style.text()) {
            links.push((target(key, s, to), response));
        }
    }
}
