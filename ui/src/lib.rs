//! PULSE window: app state and drawing. Draws `pulse::view`; never reads git itself.
//! The binary (`main.rs`) is thin so tests can drive the app without a window.
use eframe::egui::{self, Color32, RichText};
use egui_dock::{DockArea, DockState, Style, TabViewer};
use pulse::view::{QueueFilter, QueueView, RevSpec, Session};
use std::path::Path;

// Tokens from docs/UX.md and the prototype (plan section 1.8).
pub const PANEL: Color32 = Color32::from_rgb(0x1b, 0x1d, 0x24);
pub const LINE: Color32 = Color32::from_rgb(0x34, 0x36, 0x40);
pub const SELECTION: Color32 = Color32::from_rgb(0xb2, 0xa1, 0xff);
pub const MUTED: Color32 = Color32::from_rgb(0xa1, 0xa7, 0xb9);

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Tab {
    Queue,
    Inspector,
    Evidence,
    History,
}

impl Tab {
    pub fn title(self) -> &'static str {
        match self {
            Tab::Queue => "Queue",
            Tab::Inspector => "Inspector",
            Tab::Evidence => "Evidence",
            Tab::History => "History",
        }
    }
}

/// Everything the window shows. Built without a window so tests can run frames headless.
pub struct PulseApp {
    pub dock: DockState<Tab>,
    pub queue: Option<Result<QueueView, String>>,
    pub status: String,
}

struct Viewer<'a> {
    queue: &'a Option<Result<QueueView, String>>,
}

impl TabViewer for Viewer<'_> {
    type Tab = Tab;

    fn title(&mut self, tab: &mut Tab) -> egui::WidgetText {
        tab.title().into()
    }

    fn id(&mut self, tab: &mut Tab) -> egui::Id {
        egui::Id::unique(("pulse-tab", tab.title()))
    }

    /// The Queue is the only route to pending questions; it is never closable (X7).
    fn is_closeable(&self, tab: &Tab) -> bool {
        *tab != Tab::Queue
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Tab) {
        match tab {
            Tab::Queue => match self.queue {
                None => {
                    ui.label(RichText::new("No repository opened.").color(MUTED));
                }
                Some(Err(e)) => {
                    ui.label(RichText::new(format!("Cannot read repository: {e}")).color(MUTED));
                }
                Some(Ok(q)) => {
                    ui.label(
                        RichText::new(format!("{} shown of {}", q.rows.len(), q.total))
                            .color(MUTED),
                    );
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for r in &q.rows {
                            ui.label(format!("{}  {}  {}  {}", r.id, r.kind, r.status, r.title));
                        }
                    });
                }
            },
            other => {
                ui.label(RichText::new(format!("{} (placeholder)", other.title())).color(MUTED));
            }
        }
    }
}

impl PulseApp {
    pub fn new(repo: Option<&Path>) -> PulseApp {
        let mut dock = DockState::new(vec![Tab::Queue]);
        dock.main_surface_mut().split_right(
            egui_dock::NodeIndex::root(),
            0.5,
            vec![Tab::Inspector],
        );
        dock.main_surface_mut().split_below(
            egui_dock::NodeIndex::root().right(),
            0.5,
            vec![Tab::Evidence, Tab::History],
        );
        let (queue, status) = match repo {
            None => (None, "no repository".to_string()),
            Some(p) => {
                let r = Session::open(p)
                    .and_then(|s| s.queue(&RevSpec::Head, &QueueFilter::default()))
                    .map_err(|e| e.to_string());
                let status = match &r {
                    Ok(q) => format!("{} at {}", p.display(), q.commit),
                    Err(e) => e.clone(),
                };
                (Some(r), status)
            }
        };
        PulseApp {
            dock,
            queue,
            status,
        }
    }

    /// Draws one frame into `ui`. Used by the window and by headless tests.
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        apply_theme(ui.ctx());
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.label(RichText::new(&self.status).color(MUTED));
        });
        let mut viewer = Viewer { queue: &self.queue };
        DockArea::new(&mut self.dock)
            .style(Style::from_egui(ui.style()))
            .show_inside(ui, &mut viewer);
    }
}

pub fn apply_theme(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.extreme_bg_color = PANEL;
    v.faint_bg_color = LINE;
    v.selection.bg_fill = SELECTION;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, LINE);
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, MUTED);
    ctx.set_visuals(v);
}

impl eframe::App for PulseApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}
