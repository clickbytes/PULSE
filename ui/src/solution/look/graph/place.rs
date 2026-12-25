//! Where the space of the graph lands on the screen.
use super::*;

const SPACE: Vec2 = Vec2::new(800.0, 455.0);
const CENTER: Pos2 = Pos2::new(400.0, 225.0);
const SMALLEST: f32 = 0.5;
const LARGEST: f32 = 3.0;

#[derive(Clone, Copy)]
pub(super) struct Camera {
    pub zoom: f32,
    pub pan: Vec2,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: Vec2::ZERO,
        }
    }
}

impl Camera {
    pub(super) fn zoomed(self, factor: f32) -> Self {
        Self {
            zoom: (self.zoom * factor).clamp(SMALLEST, LARGEST),
            ..self
        }
    }
}

/// From the space of the graph to the screen.
#[derive(Clone, Copy)]
pub(super) struct Place {
    origin: Pos2,
    pub unit: f32,
    camera: Camera,
}

impl Place {
    pub(super) fn new(area: Rect, camera: Camera) -> Self {
        let unit = (area.width() / SPACE.x).min(area.height() / SPACE.y);
        Self {
            origin: area.center() - SPACE * unit / 2.0,
            unit,
            camera,
        }
    }

    pub(super) fn at(&self, point: Pos2) -> Pos2 {
        let moved = CENTER.to_vec2() * (1.0 - self.camera.zoom)
            + self.camera.pan
            + point.to_vec2() * self.camera.zoom;
        self.origin + moved * self.unit
    }

    pub(super) fn scale(&self) -> f32 {
        self.unit * self.camera.zoom
    }

    pub(super) fn words(&self, size: f32, strong: bool) -> FontId {
        font((size * self.scale()).clamp(8.0, size * 1.6), strong)
    }
}

/// Words on a patch of the ground, so that a link below does not cross them out.
pub(super) fn patched(ui: &Ui, at: Pos2, words: &str, font: FontId, color: Color32) -> Rect {
    let galley = ui.painter().layout_no_wrap(words.to_owned(), font, color);
    let rect = Align2::CENTER_CENTER.anchor_size(at, galley.size());
    ui.painter()
        .rect_filled(rect.expand2(egui::vec2(5.0, 2.0)), 5.0, theme::CHROME());
    ui.painter().galley(rect.min, galley, color);
    rect.expand2(egui::vec2(6.0, 4.0))
}
