//! Full record document view, separate from the compact selection preview.
use super::*;

pub(super) fn show(
    ui: &mut egui::Ui,
    m: &Model,
    answer: Option<&Result<Inspector, String>>,
    loading: Option<String>,
    id: &str,
    out: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    if let Some(message) = &loading {
        ui.label(muted(message));
    }
    let Some(answer) = answer else {
        if loading.is_none() {
            ui.label(muted(format!("Loading {id}…")));
        }
        return;
    };
    if loading.is_some() {
        ui.disable();
    }
    let record = match answer {
        Ok(record) if record.id == id => record,
        Ok(_) => {
            ui.label(RichText::new(format!("Record identity mismatch for {id}")).color(ROSE()));
            return;
        }
        Err(error) => {
            ui.label(RichText::new(format!("Error loading {id}: {error}")).color(ROSE()));
            return;
        }
    };
    if let Presence::Absent { at } = &record.presence {
        absent_box(ui, id, at);
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt((
            "record-document",
            m.repo.as_deref(),
            record.commit.as_str(),
            id,
        ))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            Frame::new()
                .inner_margin(Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    if let Some(title) = &record.title {
                        crate::widgets::record_title(ui, title);
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(id)
                                .font(crate::widgets::id_font())
                                .color(TEXT()),
                        );
                        if let Some(kind) = &record.kind {
                            ui.label(muted(kind_word(kind)));
                        }
                        if let Some(status) = &record.status {
                            status_pill(ui, status);
                        }
                        crate::widgets::copy_identifier(ui, muted(&record.commit), &record.commit);
                        if crate::widgets::compact_primary_button(ui, "Select record")
                            .on_hover_text("Select this record in the current research context")
                            .clicked()
                        {
                            out.push(Command::Select(id.to_owned()));
                        }
                        let label = format!("Show relations · {id}");
                        if ui
                            .button(&label)
                            .on_hover_text("Show relations for this document")
                            .clicked()
                        {
                            acts.push(PanelAction::ShowRelations(id.to_owned()));
                        }
                    });
                    for warning in &record.warnings {
                        ui.label(amber(warning));
                    }
                    ui.add_space(crate::theme::space::S());
                    document_body(ui, record, out);
                });
        });
}

fn document_body(ui: &mut egui::Ui, record: &Inspector, out: &mut Vec<Command>) {
    let body = record.body.as_deref().unwrap_or("");
    if !body.trim().is_empty() {
        markdown_sections(ui, body);
    } else if let Some(statement) = &record.statement {
        section_caption(ui, "Statement");
        ui.add(Label::new(crate::theme::paragraph(statement, TEXT())).wrap());
    } else {
        ui.label(muted("No document body is available at this revision."));
    }
    if !record.fields.is_empty() {
        section_caption(ui, "Record fields");
        for (key, value) in &record.fields {
            ui.vertical(|ui| {
                ui.label(muted(key));
                ui.add(Label::new(RichText::new(value).color(TEXT())).wrap());
                ui.add_space(crate::theme::space::S());
            });
        }
    }
    if !record.support.is_empty() {
        section_caption(ui, "Supporting records");
        for item in &record.support {
            let title = item.title.as_deref().unwrap_or("");
            ui.horizontal_wrapped(|ui| {
                if id_label(ui, &item.id).clicked() {
                    out.push(Command::Select(item.id.clone()));
                }
                if !title.is_empty() {
                    ui.label(muted(title));
                }
                if item.missing {
                    ui.label(RichText::new("missing at this revision").color(ROSE()));
                } else if let Some(status) = &item.status {
                    status_pill(ui, status);
                }
            });
        }
    }
}

fn markdown_sections(ui: &mut egui::Ui, markdown: &str) {
    let mut section = String::new();
    let flush = |ui: &mut egui::Ui, title: &str, content: &str| {
        if !title.is_empty() {
            section_caption(ui, title);
        }
        for para in content
            .split("\n\n")
            .map(str::trim)
            .filter(|p| !p.is_empty())
        {
            ui.add(Label::new(crate::theme::paragraph(para, TEXT())).wrap());
            ui.add_space(crate::theme::space::S());
        }
    };
    let mut title = String::new();
    for line in markdown.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            flush(ui, &title, &section);
            title = heading.trim().to_owned();
            section.clear();
        } else {
            section.push_str(line);
            section.push('\n');
        }
    }
    flush(ui, &title, &section);
}
