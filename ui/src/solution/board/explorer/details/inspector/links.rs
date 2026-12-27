//! The links of the Details pane: what kind of link it is, where it leads, and how it is known.
use super::*;

type Link = (String, TreeTarget, Action);

pub(super) fn show(
    b: &mut Board<'_>,
    ui: &mut Ui,
    target: &TreeTarget,
    links: &[Link],
) -> Option<(TreeTarget, Action)> {
    let (l, w) = (b.l, b.w);
    let exp = match target {
        TreeTarget::Claim(key) => key.resolve(w).map(|exp| (key, exp)),
        _ => None,
    };
    let projects = matches!(target, TreeTarget::Lab);
    let claims: Vec<_> = match target {
        TreeTarget::Study(node) => w
            .view
            .experiments
            .values()
            .filter(|exp| exp.node == *node)
            .map(ClaimKey::new)
            .collect(),
        _ => Vec::new(),
    };
    let folder_of = match target {
        TreeTarget::Binding(project, ..) => Some(project),
        _ => None,
    };
    if links.is_empty() && exp.is_none() && !projects && claims.is_empty() && folder_of.is_none() {
        return None;
    }
    // The counts of the lab and of a project end with their own line.
    if !matches!(target, TreeTarget::Lab | TreeTarget::Study(_)) {
        look::hairline(ui);
    }
    look::label(ui, l.t("Links", "Powiązania"));
    let mut picked = None;
    if let Some((key, exp)) = exp {
        claim(b, ui, key, exp, &mut picked);
        return picked;
    }
    if projects {
        for node in w.manifest.nodes.iter().filter(|n| n.kind == Kind::Research) {
            let to = TreeTarget::Study(node.id.clone());
            line(ui, l.t("contains", "zawiera"), &node.name, to, &mut picked);
        }
        return picked;
    }
    if let Some(project) = folder_of {
        let to = TreeTarget::Study(project.clone());
        let name = title(l, w, &to);
        line(ui, l.t("used by", "używa go"), &name, to, &mut picked);
    }
    for key in claims {
        let Some(exp) = key.resolve(w) else {
            continue;
        };
        let claim = &exp.evaluation.claim;
        let name = format!(
            "{} {}, {} {}",
            l.t("Claim", "Teza"),
            claim.alias,
            l.t("version", "wersja"),
            claim.revision
        );
        let verb = l.t("claims", "twierdzi");
        line(ui, verb, &name, TreeTarget::Claim(key), &mut picked);
    }
    let range = widgets::page_with_labels(
        ui,
        ("explorer-connections", format!("{target:?}")),
        links.len(),
        l.t("Previous connections", "Poprzednie powiązania"),
        l.t("Next connections", "Następne powiązania"),
    );
    for (label, linked, action) in &links[range] {
        match (target, linked) {
            (TreeTarget::Study(_), TreeTarget::Binding(_, repo, root)) => {
                let folder = l.t("Folder", "Folder");
                let name = match root.as_str() {
                    "" | "." => format!("{folder} {repo}"),
                    root => format!("{folder} {repo}/{root}"),
                };
                line(ui, l.t("uses", "używa"), &name, linked.clone(), &mut picked);
            }
            _ => {
                if widgets::reveal_focus(ui.link(label)).clicked() {
                    picked = Some((linked.clone(), *action));
                }
            }
        }
    }
    picked
}

/// The kind of link in quiet words, then where it leads; the link is read with both.
fn line(
    ui: &mut Ui,
    verb: &str,
    name: &str,
    to: TreeTarget,
    picked: &mut Option<(TreeTarget, Action)>,
) {
    let read = format!("{verb} → {name}");
    ui.push_id(&read, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.weak(format!("{verb} →"));
            let link = widgets::reveal_focus(ui.link(name));
            if link.accessible_name(&read).clicked() {
                *picked = Some((to, Action::Open));
            }
        });
    });
}

fn claim(
    b: &mut Board<'_>,
    ui: &mut Ui,
    key: &ClaimKey,
    exp: &pulse::solution::experiment::Experiment,
    picked: &mut Option<(TreeTarget, Action)>,
) {
    let (l, w) = (b.l, b.w);
    let tasks = b.tasks.map(|tasks| tasks.all());
    let Some(summary) = claim_page::summary(w, tasks, key) else {
        return;
    };
    let mut found = false;
    for (index, relation) in lineage::claim_findings(exp).enumerate() {
        found = true;
        let words = match relation.role.as_str() {
            "supports" => l.t("← supported by", "← wspierana przez"),
            "challenges" => l.t("← disagrees with", "← nie zgadza się z"),
            _ => l.t("← linked from", "← powiązana z"),
        };
        ui.push_id(("relation", index), |ui| {
            look::row::strip(ui, |ui| {
                ui.weak(words);
                let name = format!("{} · {}", relation.source, relation.role);
                let token = look::token_link(ui, &relation.source, Ink::Text);
                if token.accessible_name(name).clicked() {
                    let to = TreeTarget::Finding(key.clone(), relation.source.clone());
                    *picked = Some((to, Action::Open));
                }
                ui.weak(format!("“{}”", relation.qualification));
            });
        });
    }
    for (index, (name, qualification, written)) in summary.tests.iter().enumerate() {
        found = true;
        ui.push_id(("tests", index), |ui| {
            look::row::strip(ui, |ui| {
                ui.weak(l.t("tests →", "sprawdza →"));
                look::token(ui, name, Ink::Text);
                ui.weak(qualification);
                if !written {
                    ui.weak(l.t("not written down", "nie zapisano"));
                }
            });
        });
    }
    // Said once for the lines above; the earlier version below is not one of them.
    if found {
        ui.weak(l.t(
            "The results and the hypotheses above are from the history file: PULSE has not run or checked them.",
            "Wyniki i hipotezy powyżej pochodzą z pliku historii: PULSE ich nie uruchomił ani nie sprawdził.",
        ));
    }
    if let Some(previous) = summary.previous {
        found = true;
        look::row::strip(ui, |ui| {
            ui.weak(l.t("← earlier version", "← wcześniejsza wersja"));
            look::token(ui, &format!("{} v{previous}", summary.alias), Ink::Text);
        });
    }
    if !found {
        look::empty(
            ui,
            l.t("No link is written down", "Nie zapisano żadnego powiązania"),
        );
    }
}
