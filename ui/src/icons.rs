//! The window's icons: Lucide (ISC licence, `ui/assets/icons/`), one icon per concept. The SVG
//! elements are copied from the `lucide-static` package, the stroke is `ICON_STROKE` on the
//! 24 x 24 grid. Callers name a concept (`Icon`) or, for older code, a concept word (`from_name`).
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use eframe::egui::{self, Color32, Rect};

/// Stroke width on the 24 grid at 16 px: 2.25 is 1.5 px, as strong as the 13 px text next to it.
/// Other sizes scale it to keep 1.5 px (`stroke_for`).
pub const ICON_STROKE: f32 = 2.25;

/// One variant per concept. The order is the order of `DEFS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Queue,
    History,
    Relations,
    Inspector,
    Evidence,
    Explorer,
    Labs,
    Projects,
    Head,
    Open,
    Help,
    Questions,
    Tasks,
    Decisions,
    Claims,
    Iterations,
    Sources,
    Conflicts,
    Hypotheses,
    Findings,
    Datasets,
    Experiments,
    Search,
    ChevronRight,
    ChevronDown,
    Plus,
    ArrowUpRight,
    Alert,
    Target,
    Check,
    Link,
    Grid,
    Back,
    Forward,
    Refresh,
    Settings,
    More,
    Expand,
    Shrink,
    Minus,
    CollapseAll,
    /// A box in three dimensions.
    Cube,
    /// A play triangle.
    Play,
    /// A page with a turned corner and lines.
    File,
    /// A cross.
    Close,
    /// A terminal window with a prompt.
    Terminal,
    /// Angle brackets and a slash.
    Code,
    /// The return arrow.
    Enter,
    /// Four corners.
    Corners,
    /// A cog.
    Gear,
    /// A line that forks.
    Branch,
    /// A ring, its centre and four ticks.
    Aim,
    /// A laboratory flask.
    Flask,
    /// A folder with a tab.
    Folder,
    /// Three linked nodes.
    Network,
    /// A clock face.
    Clock,
}

struct Def {
    /// The icon this row describes; read by the table-order test only.
    #[cfg_attr(not(test), allow(dead_code))]
    icon: Icon,
    /// The concept word code and tests use.
    name: &'static str,
    /// The Lucide icon name, or `mockup-<name>` for a drawing of the mockup's `theme/icons.json`.
    lucide: &'static str,
    /// The SVG elements inside the `<svg>`, geometry only.
    inner: &'static str,
}

const fn def(icon: Icon, name: &'static str, lucide: &'static str, inner: &'static str) -> Def {
    Def {
        icon,
        name,
        lucide,
        inner,
    }
}

const DEFS: &[Def] = &[
    def(
        Icon::Queue,
        "queue",
        "inbox",
        r#"<polyline points="22 12 16 12 14 15 10 15 8 12 2 12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11"/>"#,
    ),
    def(
        Icon::History,
        "history",
        "history",
        r#"<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l4 2"/>"#,
    ),
    def(
        Icon::Relations,
        "relations",
        "share-2",
        r#"<circle cx="18" cy="5" r="3"/><circle cx="6" cy="12" r="3"/><circle cx="18" cy="19" r="3"/><line x1="8.59" x2="15.42" y1="13.51" y2="17.49"/><line x1="15.41" x2="8.59" y1="6.51" y2="10.49"/>"#,
    ),
    def(
        Icon::Inspector,
        "inspector",
        "panel-right",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M15 3v18"/>"#,
    ),
    def(
        Icon::Evidence,
        "evidence",
        "file-search",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><circle cx="11.5" cy="14.5" r="2.5"/><path d="M13.3 16.3 15 18"/>"#,
    ),
    def(
        Icon::Explorer,
        "explorer",
        "folder-tree",
        r#"<path d="M20 10a1 1 0 0 0 1-1V6a1 1 0 0 0-1-1h-2.5a1 1 0 0 1-.8-.4l-.9-1.2A1 1 0 0 0 15 3h-2a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1Z"/><path d="M20 21a1 1 0 0 0 1-1v-3a1 1 0 0 0-1-1h-2.9a1 1 0 0 1-.88-.55l-.42-.85a1 1 0 0 0-.92-.6H13a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1Z"/><path d="M3 5a2 2 0 0 0 2 2h3"/><path d="M3 3v13a2 2 0 0 0 2 2h3"/>"#,
    ),
    def(
        Icon::Labs,
        "labs",
        "flask-conical",
        r#"<path d="M14 2v6a2 2 0 0 0 .245.96l5.51 10.08A2 2 0 0 1 18 22H6a2 2 0 0 1-1.755-2.96l5.51-10.08A2 2 0 0 0 10 8V2"/><path d="M6.453 15h11.094"/><path d="M8.5 2h7"/>"#,
    ),
    def(
        Icon::Projects,
        "projects",
        "folder",
        r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>"#,
    ),
    def(
        Icon::Head,
        "head",
        "git-commit-horizontal",
        r#"<circle cx="12" cy="12" r="3"/><line x1="3" x2="9" y1="12" y2="12"/><line x1="15" x2="21" y1="12" y2="12"/>"#,
    ),
    def(
        Icon::Open,
        "open",
        "folder-open",
        r#"<path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"/>"#,
    ),
    def(
        Icon::Help,
        "help",
        "keyboard",
        r#"<path d="M10 8h.01"/><path d="M12 12h.01"/><path d="M14 8h.01"/><path d="M16 12h.01"/><path d="M18 8h.01"/><path d="M6 8h.01"/><path d="M7 16h10"/><path d="M8 12h.01"/><rect width="20" height="16" x="2" y="4" rx="2"/>"#,
    ),
    def(
        Icon::Questions,
        "questions",
        "circle-help",
        r#"<circle cx="12" cy="12" r="10"/><path d="M9 9.5a3 2.5 0 0 1 6 0c0 2-2 2-3 3.5"/><path d="M12 17h.01"/>"#,
    ),
    def(
        Icon::Tasks,
        "tasks",
        "circle-dot",
        r#"<circle cx="12" cy="12" r="1"/><circle cx="12" cy="12" r="10"/>"#,
    ),
    def(
        Icon::Decisions,
        "decisions",
        "scale",
        r#"<path d="M12 3v18"/><path d="m19 8 3 8a5 5 0 0 1-6 0zV7"/><path d="M3 7h1a17 17 0 0 0 8-2 17 17 0 0 0 8 2h1"/><path d="m5 8 3 8a5 5 0 0 1-6 0zV7"/><path d="M7 21h10"/>"#,
    ),
    def(
        Icon::Claims,
        "claims",
        "quote",
        r#"<path d="M16 3a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2 1 1 0 0 1 1 1v1a2 2 0 0 1-2 2 1 1 0 0 0-1 1v2a1 1 0 0 0 1 1 6 6 0 0 0 6-6V5a2 2 0 0 0-2-2z"/><path d="M5 3a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2 1 1 0 0 1 1 1v1a2 2 0 0 1-2 2 1 1 0 0 0-1 1v2a1 1 0 0 0 1 1 6 6 0 0 0 6-6V5a2 2 0 0 0-2-2z"/>"#,
    ),
    def(
        Icon::Iterations,
        "iterations",
        "repeat-2",
        r#"<path d="m2 9 3-3 3 3"/><path d="M13 18H7a2 2 0 0 1-2-2V6"/><path d="m22 15-3 3-3-3"/><path d="M11 6h6a2 2 0 0 1 2 2v10"/>"#,
    ),
    def(
        Icon::Sources,
        "sources",
        "book-open",
        r#"<path d="M12 5v16"/><path d="M20.001 19A2 2 0 0 0 22 17V5a2 2 0 0 0-1.999-2L16 3.002A5 5 0 0 0 12 5a5 5 0 0 0-4-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 1.999 2H8a5 5 0 0 1 4 2 5 5 0 0 1 4-2z"/>"#,
    ),
    def(
        Icon::Conflicts,
        "conflicts",
        "triangle-alert",
        r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4"/><path d="M12 17h.01"/>"#,
    ),
    def(
        Icon::Hypotheses,
        "hypotheses",
        "lightbulb",
        r#"<path d="M15 14c.2-1 .7-1.7 1.5-2.5 1-.9 1.5-2.2 1.5-3.5A6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5"/><path d="M9 18h6"/><path d="M10 22h4"/>"#,
    ),
    def(
        Icon::Findings,
        "findings",
        "microscope",
        r#"<path d="M6 18h8"/><path d="M3 22h18"/><path d="M14 22a7 7 0 1 0 0-14h-1"/><path d="M9 14h2"/><path d="M9 12a2 2 0 0 1-2-2V6h6v4a2 2 0 0 1-2 2Z"/><path d="M12 6V3a1 1 0 0 0-1-1H9a1 1 0 0 0-1 1v3"/>"#,
    ),
    def(
        Icon::Datasets,
        "datasets",
        "database",
        r#"<ellipse cx="12" cy="5" rx="9" ry="3"/><path d="M3 5v14a9 3 0 0 0 18 0V5"/><path d="M3 12a9 3 0 0 0 18 0"/>"#,
    ),
    def(
        Icon::Experiments,
        "experiments",
        "beaker",
        r#"<path d="M4.5 3h15"/><path d="M6 3v16a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V3"/><path d="M6 14h12"/>"#,
    ),
    def(
        Icon::Search,
        "search",
        "search",
        r#"<path d="m21 21-4.34-4.34"/><circle cx="11" cy="11" r="8"/>"#,
    ),
    def(
        Icon::ChevronRight,
        "chev",
        "chevron-right",
        r#"<path d="m9 18 6-6-6-6"/>"#,
    ),
    def(
        Icon::ChevronDown,
        "down",
        "chevron-down",
        r#"<path d="m6 9 6 6 6-6"/>"#,
    ),
    def(
        Icon::Plus,
        "plus",
        "plus",
        r#"<path d="M5 12h14"/><path d="M12 5v14"/>"#,
    ),
    def(
        Icon::ArrowUpRight,
        "out",
        "arrow-up-right",
        r#"<path d="M7 7h10v10"/><path d="M7 17 17 7"/>"#,
    ),
    def(
        Icon::Alert,
        "alert",
        "circle-slash",
        r#"<circle cx="12" cy="12" r="10"/><line x1="9" x2="15" y1="15" y2="9"/>"#,
    ),
    def(
        Icon::Target,
        "target",
        "target",
        r#"<circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="6"/><circle cx="12" cy="12" r="2"/>"#,
    ),
    def(
        Icon::Check,
        "check",
        "check",
        r#"<path d="M20 6 9 17l-5-5"/>"#,
    ),
    def(
        Icon::Link,
        "link",
        "link",
        r#"<path d="m11 6 1.5-1.5a5 5 0 0 1 8.415 3.51A5 5 0 0 1 19.5 11.5L18 13"/><path d="m13 18-1.5 1.5a5 5 0 0 1-8.415-3.51A5 5 0 0 1 4.5 12.5L6 11"/><path d="m9 15 6-6"/>"#,
    ),
    def(
        Icon::Grid,
        "grid",
        "layout-grid",
        r#"<rect width="7" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="14" y="3" rx="1"/><rect width="7" height="7" x="14" y="14" rx="1"/><rect width="7" height="7" x="3" y="14" rx="1"/>"#,
    ),
    def(
        Icon::Back,
        "back",
        "arrow-left",
        r#"<path d="m12 19-7-7 7-7"/><path d="M19 12H5"/>"#,
    ),
    def(
        Icon::Forward,
        "forward",
        "arrow-right",
        r#"<path d="M5 12h14"/><path d="m12 5 7 7-7 7"/>"#,
    ),
    def(
        Icon::Refresh,
        "refresh",
        "refresh-cw",
        r#"<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>"#,
    ),
    def(
        Icon::Settings,
        "settings",
        "settings",
        r#"<path d="M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051 a2.34 2.34 0 0 0 3.319-1.915"/><circle cx="12" cy="12" r="3"/>"#,
    ),
    def(
        Icon::More,
        "more",
        "ellipsis",
        r#"<circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/>"#,
    ),
    def(
        Icon::Expand,
        "expand",
        "maximize",
        r#"<path d="M8 3H5a2 2 0 0 0-2 2v3"/><path d="M21 8V5a2 2 0 0 0-2-2h-3"/><path d="M3 16v3a2 2 0 0 0 2 2h3"/><path d="M16 21h3a2 2 0 0 0 2-2v-3"/>"#,
    ),
    def(
        Icon::Shrink,
        "shrink",
        "minimize",
        r#"<path d="M8 3v3a2 2 0 0 1-2 2H3"/><path d="M21 8h-3a2 2 0 0 1-2-2V3"/><path d="M3 16h3a2 2 0 0 1 2 2v3"/><path d="M16 21v-3a2 2 0 0 1 2-2h3"/>"#,
    ),
    def(Icon::Minus, "minus", "minus", r#"<path d="M5 12h14"/>"#),
    def(
        Icon::CollapseAll,
        "collapse all",
        "chevrons-down-up",
        r#"<path d="m7 20 5-5 5 5"/><path d="m7 4 5 5 5-5"/>"#,
    ),
    def(
        Icon::Cube,
        "cube",
        "mockup-cube",
        r#"<path d="M12 2l9 5v10l-9 5-9-5V7ZM3 7l9 5 9-5M12 12v10"/>"#,
    ),
    def(
        Icon::Play,
        "play",
        "mockup-play",
        r#"<path d="M6 4l13 8-13 8Z"/>"#,
    ),
    def(
        Icon::File,
        "file",
        "mockup-file",
        r#"<path d="M5 2h9l5 5v15H5ZM14 2v6h5M8 12h8M8 16h6"/>"#,
    ),
    def(
        Icon::Close,
        "close",
        "mockup-x",
        r#"<path d="M5 5l14 14M19 5L5 19"/>"#,
    ),
    def(
        Icon::Terminal,
        "terminal",
        "mockup-term",
        r#"<path d="M3 4h18v16H3ZM6 9l4 3-4 3M12 16h5"/>"#,
    ),
    def(
        Icon::Code,
        "code",
        "mockup-code",
        r#"<path d="M8 6l-6 6 6 6M16 6l6 6-6 6M14 3l-4 18"/>"#,
    ),
    def(
        Icon::Enter,
        "enter",
        "mockup-enter",
        r#"<path d="M20 5v10H4m6-6-6 6 6 6"/>"#,
    ),
    def(
        Icon::Corners,
        "corners",
        "mockup-expand",
        r#"<path d="M3 9V3h6M15 3h6v6M21 15v6h-6M9 21H3v-6"/>"#,
    ),
    def(
        Icon::Gear,
        "gear",
        "mockup-gear",
        r#"<path d="M12 8a4 4 0 1 0 .1 0ZM12 2v2M12 20v2M2 12h2M20 12h2M5 5l2 2M17 17l2 2M5 19l2-2M17 7l2-2M20 12a8 8 0 1 0-16 0 8 8 0 1 0 16 0"/>"#,
    ),
    def(
        Icon::Branch,
        "branch",
        "mockup-branch",
        r#"<path d="M6 2v13m0 0a3 3 0 1 0 0 6 3 3 0 1 0 0-6ZM18 3a3 3 0 1 0 0 6 3 3 0 1 0 0-6ZM18 9q0 6-9 8"/>"#,
    ),
    def(
        Icon::Aim,
        "aim",
        "mockup-target",
        r#"<path d="M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M16 12a4 4 0 1 1-8 0 4 4 0 1 1 8 0M12 1v5M12 18v5M1 12h5M18 12h5"/>"#,
    ),
    def(
        Icon::Flask,
        "flask",
        "mockup-flask",
        r#"<path d="M9 3h6M10 3v7L4 20q0 1 2 1h12q2 0 2-1l-6-10V3M8 14h8"/>"#,
    ),
    def(
        Icon::Folder,
        "folder",
        "mockup-folder",
        r#"<path d="M3 19V5h7l2 3h9v11Z"/>"#,
    ),
    def(
        Icon::Network,
        "network",
        "mockup-link",
        r#"<path d="M12 8a3 3 0 1 0 0-6 3 3 0 1 0 0 6ZM5 22a3 3 0 1 0 0-6 3 3 0 1 0 0 6ZM19 22a3 3 0 1 0 0-6 3 3 0 1 0 0 6ZM12 8v4M5 16v-4h14v4"/>"#,
    ),
    def(
        Icon::Clock,
        "clock",
        "mockup-clock",
        r#"<path d="M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 7v5l4 2"/>"#,
    ),
];

impl Icon {
    /// Every icon, in `DEFS` order.
    pub const ALL: &'static [Icon] = &[
        Icon::Queue,
        Icon::History,
        Icon::Relations,
        Icon::Inspector,
        Icon::Evidence,
        Icon::Explorer,
        Icon::Labs,
        Icon::Projects,
        Icon::Head,
        Icon::Open,
        Icon::Help,
        Icon::Questions,
        Icon::Tasks,
        Icon::Decisions,
        Icon::Claims,
        Icon::Iterations,
        Icon::Sources,
        Icon::Conflicts,
        Icon::Hypotheses,
        Icon::Findings,
        Icon::Datasets,
        Icon::Experiments,
        Icon::Search,
        Icon::ChevronRight,
        Icon::ChevronDown,
        Icon::Plus,
        Icon::ArrowUpRight,
        Icon::Alert,
        Icon::Target,
        Icon::Check,
        Icon::Link,
        Icon::Grid,
        Icon::Back,
        Icon::Forward,
        Icon::Refresh,
        Icon::Settings,
        Icon::More,
        Icon::Expand,
        Icon::Shrink,
        Icon::Minus,
        Icon::CollapseAll,
        Icon::Cube,
        Icon::Play,
        Icon::File,
        Icon::Close,
        Icon::Terminal,
        Icon::Code,
        Icon::Enter,
        Icon::Corners,
        Icon::Gear,
        Icon::Branch,
        Icon::Aim,
        Icon::Flask,
        Icon::Folder,
        Icon::Network,
        Icon::Clock,
    ];

    fn def(self) -> &'static Def {
        &DEFS[self as usize]
    }

    /// The concept word, for example "queue".
    pub fn name(self) -> &'static str {
        self.def().name
    }
}

/// The stroke on the 24 grid that draws `ICON_STROKE * 16 / 24` = 1.5 px lines at `px` size, in
/// steps of 0.25 so the image cache stays small. At 16 px it is `ICON_STROKE`.
fn stroke_for(px: f32) -> f32 {
    let w = ICON_STROKE * 16.0 / px.clamp(10.0, 32.0);
    (w * 4.0).round() / 4.0
}

/// (uri, svg) of an icon drawn at `px` size, built once per icon and stroke: egui keys its image
/// cache on the uri.
fn rendered(icon: Icon, px: f32) -> (&'static str, &'static str) {
    type Cache = Mutex<HashMap<(usize, u32), (&'static str, &'static str)>>;
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let stroke = stroke_for(px);
    let key = (icon as usize, (stroke * 100.0) as u32);
    let mut cache = CACHE.get_or_init(Default::default).lock().unwrap();
    *cache.entry(key).or_insert_with(|| {
        let d = icon.def();
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="{stroke}" stroke-linecap="round" stroke-linejoin="round">{}</svg>"#,
            d.inner
        );
        let uri = format!("bytes://pulse-lucide-{}-{stroke}.svg", d.lucide);
        (
            &*Box::leak(uri.into_boxed_str()),
            &*Box::leak(svg.into_boxed_str()),
        )
    })
}

/// The icon as a 16 px image tinted `color`, for buttons that lay out an image.
pub fn image(icon: Icon, color: Color32) -> egui::Image<'static> {
    image_sized(icon, color, 16.0)
}

/// The icon as an image tinted `color`, drawn for a square of `px`.
pub fn image_sized(icon: Icon, color: Color32, px: f32) -> egui::Image<'static> {
    let (uri, svg) = rendered(icon, px);
    egui::Image::from_bytes(uri, svg.as_bytes()).tint(color)
}

/// Paints `icon` in `rect`, tinted `color`; the stroke is 1.5 px whatever the size.
pub fn paint(ui: &egui::Ui, icon: Icon, rect: Rect, color: Color32) {
    image_sized(icon, color, rect.height()).paint_at(ui, rect);
}

/// The icon of a record kind: the kind directory or its singular, "registry claim" and "absent".
pub fn for_kind(kind: &str) -> Icon {
    match kind {
        "claims" | "claim" | "registry claim" => Icon::Claims,
        "questions" | "question" => Icon::Questions,
        "tasks" | "task" => Icon::Tasks,
        "decisions" | "decision" => Icon::Decisions,
        "sources" | "source" => Icon::Sources,
        "iterations" | "iteration" => Icon::Iterations,
        "conflicts" | "conflict" => Icon::Conflicts,
        "hypotheses" | "hypothesis" => Icon::Hypotheses,
        "findings" | "finding" => Icon::Findings,
        "datasets" | "dataset" => Icon::Datasets,
        "experiments" | "experiment" => Icon::Experiments,
        "absent" => Icon::Alert,
        _ => Icon::Grid,
    }
}

/// The icon of a dock tab, by its title.
pub fn for_tab(title: &str) -> Icon {
    match title {
        "Explorer" => Icon::Explorer,
        "Queue" => Icon::Queue,
        "Relations" => Icon::Relations,
        "Evidence" => Icon::Evidence,
        "History" => Icon::History,
        _ => Icon::Inspector,
    }
}

/// A kind of thing in a lab, as the mockup's framework names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Thing {
    Lab,
    Project,
    Question,
    Hypothesis,
    Claim,
    Experiment,
    Run,
    Result,
    Data,
    Folder,
    File,
}

/// The one sign of a kind of thing: the same in the tree, on tabs, in Details, on the map and
/// in the palette, and the one the mockup draws for it. `const` for the tables that hold it.
pub const fn of(thing: Thing) -> Icon {
    match thing {
        Thing::Lab | Thing::Experiment => Icon::Flask,
        Thing::Project => Icon::Cube,
        Thing::Question => Icon::Search,
        Thing::Hypothesis => Icon::Branch,
        Thing::Claim => Icon::Aim,
        Thing::Run => Icon::Play,
        Thing::Result => Icon::Check,
        Thing::Data => Icon::Grid,
        Thing::Folder => Icon::Folder,
        Thing::File => Icon::File,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn table_order_matches_the_enum() {
        assert_eq!(DEFS.len(), Icon::ALL.len());
        for (i, d) in DEFS.iter().enumerate() {
            assert_eq!(d.icon as usize, i, "{} is out of order", d.name);
            assert_eq!(Icon::ALL[i], d.icon);
        }
    }

    #[test]
    fn every_concept_has_its_own_icon() {
        let mut lucide = HashSet::new();
        let mut names = HashSet::new();
        let mut icons = HashSet::new();
        for d in DEFS {
            assert!(icons.insert(d.icon), "{:?} is listed twice", d.icon);
            assert!(lucide.insert(d.lucide), "{} is used twice", d.lucide);
            assert!(names.insert(d.name), "concept {} is listed twice", d.name);
        }
    }

    #[test]
    fn every_icon_renders() {
        for &i in Icon::ALL {
            assert!(
                i.def().inner.starts_with('<'),
                "{} has no elements",
                i.name()
            );
            let svg = rendered(i, 16.0).1;
            assert!(svg.contains("</svg>") && svg.contains(i.def().inner));
            assert!(rendered(i, 20.0).1.contains("stroke-width=\"1.75\""));
        }
    }

    #[test]
    fn a_kind_directory_and_its_singular_share_an_icon_and_unknown_kinds_get_the_grid() {
        for (plural, singular) in [
            ("claims", "claim"),
            ("questions", "question"),
            ("tasks", "task"),
            ("decisions", "decision"),
            ("sources", "source"),
            ("iterations", "iteration"),
        ] {
            assert_eq!(for_kind(plural), for_kind(singular), "{plural}");
            assert_ne!(for_kind(plural), Icon::Grid, "{plural}");
        }
        assert_eq!(for_kind("registry claim"), for_kind("claims"));
        assert_eq!(for_kind("no such kind"), Icon::Grid);
    }

    #[test]
    fn concepts_map_to_distinct_icons() {
        // The concept table: kinds, tabs and the rail/header places, no two share an Icon.
        let kinds = [
            "claims",
            "questions",
            "tasks",
            "decisions",
            "sources",
            "iterations",
            "conflicts",
            "hypotheses",
            "findings",
            "datasets",
            "experiments",
            "absent",
        ];
        let tabs = [
            "Explorer",
            "Queue",
            "Relations",
            "Evidence",
            "History",
            "Inspector",
        ];
        let mut table: Vec<(String, Icon)> = kinds
            .iter()
            .map(|k| (format!("kind {k}"), for_kind(k)))
            .collect();
        table.extend(tabs.iter().map(|t| (format!("tab {t}"), for_tab(t))));
        table.extend(
            [
                ("rail labs", Icon::Labs),
                ("rail projects", Icon::Projects),
                ("rail link", Icon::Link),
                ("head", Icon::Head),
                ("open", Icon::Open),
                ("help", Icon::Help),
                ("search", Icon::Search),
            ]
            .map(|(n, i)| (n.to_string(), i)),
        );
        for (i, (a, ia)) in table.iter().enumerate() {
            for (b, ib) in &table[i + 1..] {
                assert_ne!(ia, ib, "{a} and {b} share an icon");
            }
        }
        assert_eq!(for_kind("question"), for_kind("questions"));
        assert_ne!(for_kind("whatever"), for_kind("claims"));
    }

    fn mockup(file: &str) -> serde_json::Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../design/mockup/workbench")
            .join(file);
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap()
    }

    #[test]
    fn every_mockup_drawing_is_the_one_in_the_mockup() {
        let icons = mockup("theme/icons.json");
        let mut checked = 0;
        for d in DEFS {
            let Some(name) = d.lucide.strip_prefix("mockup-") else {
                continue;
            };
            let path = icons["icons"][name]["path"]
                .as_str()
                .unwrap_or_else(|| panic!("the mockup has no drawing {name}"));
            assert_eq!(d.inner, format!(r#"<path d="{path}"/>"#), "{}", d.name);
            checked += 1;
        }
        assert_eq!(checked, 15);
    }

    /// The kinds the rows of the mockup's tree have, each with its sign.
    fn rows(value: &serde_json::Value, seen: &mut HashSet<String>) {
        match value {
            serde_json::Value::Object(map) => {
                let kind = map.get("kind").and_then(|kind| kind.as_str());
                let icon = map.get("icon").and_then(|icon| icon.as_str());
                if let (Some(kind), Some(icon)) = (kind, icon) {
                    let thing = match kind {
                        "Project" => Some(Thing::Project),
                        "Question" => Some(Thing::Question),
                        "Claim" => Some(Thing::Claim),
                        "Experiment" => Some(Thing::Experiment),
                        "Run" => Some(Thing::Run),
                        "Data set" | "Part of a data set" => Some(Thing::Data),
                        "Hypothesis" => Some(Thing::Hypothesis),
                        "Folder" => Some(Thing::Folder),
                        "File" => Some(Thing::File),
                        _ => None,
                    };
                    if let Some(thing) = thing {
                        let drawn = match icon {
                            "cube" => Icon::Cube,
                            "search" => Icon::Search,
                            "target" => Icon::Aim,
                            "flask" => Icon::Flask,
                            "play" => Icon::Play,
                            "grid" => Icon::Grid,
                            "branch" => Icon::Branch,
                            "folder" => Icon::Folder,
                            "file" => Icon::File,
                            other => panic!("{kind} is drawn with {other}"),
                        };
                        assert_eq!(of(thing), drawn, "{kind}");
                        seen.insert(kind.to_owned());
                    }
                }
                map.values().for_each(|value| rows(value, seen));
            }
            serde_json::Value::Array(list) => list.iter().for_each(|value| rows(value, seen)),
            _ => {}
        }
    }

    #[test]
    fn every_kind_of_thing_has_the_sign_the_mockup_draws() {
        let mut seen = HashSet::new();
        rows(&mockup("content/lab/rows.json"), &mut seen);
        assert_eq!(seen.len(), 10, "{seen:?}");
        // A result's row says its state with a check or a triangle; the kind itself is the check.
        assert_eq!(of(Thing::Result), Icon::Check);
    }
}
