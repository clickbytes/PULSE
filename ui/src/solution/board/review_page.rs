//! One result to judge and the form for the person's judgement.
use super::*;
use pulse::verification::{
    Action, Decision, ReviewRecord, ReviewResult, ReviewedMaterial, SignatureMeaning,
};

mod evidence;
#[cfg(test)]
mod tests;
mod view;

pub(super) use view::show;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(in crate::solution) struct ReviewKey {
    /// The project, so the page can be opened and listed without the check database.
    pub node: String,
    pub task: String,
    pub attempt: String,
    pub finding: String,
    pub sample: String,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Tab {
    #[default]
    Changes,
    Data,
    Log,
}

/// What the person has chosen so far. Nothing is chosen for them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Form {
    pub tab: Tab,
    pub reviewed: BTreeSet<ReviewedMaterial>,
    pub meaning: Option<SignatureMeaning>,
    pub mistake: Option<bool>,
    pub reason: String,
}

pub(super) const MATERIALS: [ReviewedMaterial; 3] = [
    ReviewedMaterial::RawData,
    ReviewedMaterial::Analysis,
    ReviewedMaterial::Interpretation,
];

pub(super) const MEANINGS: [SignatureMeaning; 3] = [
    SignatureMeaning::Reviewed,
    SignatureMeaning::Approved,
    SignatureMeaning::Authored,
];

pub(super) fn material_word(l: Lang, material: ReviewedMaterial) -> &'static str {
    match material {
        ReviewedMaterial::RawData => l.t("the original data", "oryginalne dane"),
        ReviewedMaterial::Analysis => l.t("the calculation", "obliczenie"),
        ReviewedMaterial::Interpretation => l.t("the conclusion", "wniosek"),
    }
}

pub(super) fn meaning_word(l: Lang, meaning: SignatureMeaning) -> &'static str {
    match meaning {
        SignatureMeaning::Reviewed => l.t("I checked it", "Sprawdziłem(-am) to"),
        SignatureMeaning::Approved => l.t("I approve it", "Zatwierdzam to"),
        SignatureMeaning::Authored => l.t("I wrote it", "To moje opracowanie"),
    }
}

pub(super) fn mistake_word(l: Lang, mistake: bool) -> &'static str {
    match mistake {
        true => l.t("Found a mistake", "Znaleziono błąd"),
        false => l.t("No mistake found", "Nie znaleziono błędu"),
    }
}

/// The words on the two buttons. A value within its limit is never said to speak for the claim.
pub(super) fn button_word(l: Lang, decision: Decision, over: bool) -> &'static str {
    match decision {
        Decision::Accept if over => l.t(
            "Count this result against the claim",
            "Zalicz ten wynik przeciw tezie",
        ),
        Decision::Accept => l.t("Count this result", "Zalicz ten wynik"),
        Decision::Dismiss => l.t("Do not count this result", "Nie zaliczaj tego wyniku"),
    }
}

impl Form {
    /// What a judgement still lacks, in the order of the form.
    pub fn missing(&self, l: Lang, name: &str) -> Vec<&'static str> {
        [
            (name.trim().is_empty(), l.t("your name", "imię")),
            (
                self.reviewed.is_empty(),
                l.t("what you looked at", "co obejrzano"),
            ),
            (
                self.meaning.is_none(),
                l.t("what your signature means", "znaczenie podpisu"),
            ),
            (
                self.mistake.is_none(),
                l.t("whether you found a mistake", "czy znaleziono błąd"),
            ),
            (
                self.reason.trim().is_empty(),
                l.t("the reason", "uzasadnienie"),
            ),
        ]
        .into_iter()
        .filter_map(|(missing, name)| missing.then_some(name))
        .collect()
    }

    /// The declared fields. A found mistake is described by the reason.
    pub fn record(&self) -> ReviewRecord {
        ReviewRecord {
            reviewed: Some(self.reviewed.clone()).filter(|chosen| !chosen.is_empty()),
            meaning: self.meaning,
            result: self.mistake.map(|mistake| match mistake {
                true => ReviewResult::IssuesFound {
                    issues: vec![self.reason.trim().into()],
                },
                false => ReviewResult::NoIssuesFound,
            }),
        }
    }

    /// The store action of a button, or nothing while something is missing.
    pub fn action(&self, key: &ReviewKey, name: &str, decision: Decision) -> Option<Action> {
        self.missing(Lang(false), name)
            .is_empty()
            .then(|| Action::Assess {
                task: key.task.clone(),
                attempt: key.attempt.clone(),
                finding: key.finding.clone(),
                decision,
                reviewer: name.trim().into(),
                reason: self.reason.trim().into(),
                record: self.record(),
            })
    }

    /// One sentence that says what a click on a button stores.
    pub fn saves(&self, l: Lang) -> String {
        let looked: Vec<_> = self
            .reviewed
            .iter()
            .map(|material| material_word(l, *material))
            .collect();
        let looked = match looked.is_empty() {
            true => l
                .t("(nothing chosen to look at)", "(nie wybrano, co obejrzano)")
                .into(),
            false => looked.join(", "),
        };
        let found = self.mistake.map_or_else(
            || l.t("(finding not chosen)", "(nie wybrano wyniku)"),
            |mistake| match mistake {
                true => l.t("found a mistake", "znaleziono błąd"),
                false => l.t("found no mistake", "nie znaleziono błędu"),
            },
        );
        if l.0 {
            let meaning = self.meaning.map_or_else(
                || "(nie wybrano)".into(),
                |meaning| format!("„{}”", meaning_word(l, meaning)),
            );
            format!(
                "Kliknięcie przycisku zapisze: znaczenie podpisu {meaning}; obejrzane: {looked}; {found}; a także uzasadnienie, imię i wybrany przycisk."
            )
        } else {
            let verb = match self.meaning {
                Some(SignatureMeaning::Reviewed) => "checked",
                Some(SignatureMeaning::Approved) => "approve",
                Some(SignatureMeaning::Authored) => "wrote",
                None => "(what your signature means: not chosen)",
            };
            format!(
                "Clicking a button saves: you {verb} {looked}, {found}, together with your reason, your name and your choice of button."
            )
        }
    }
}
