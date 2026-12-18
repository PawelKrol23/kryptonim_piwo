//! Draw the connections selected by the domain table (PIWO03).
use eframe::egui::{Color32, Painter, Rect, Stroke, vec2};
use piwo_app::TerrainElement;

pub fn draw(painter: &Painter, rect: Rect, terrain: &TerrainElement) {
    if rect.width() < 7.0 {
        return;
    }
    let center = rect.center();
    let width = (rect.width() * 0.16).clamp(1.0, 6.0);
    let color = Color32::from_white_alpha(170);
    for &(dx, dy) in terrain.connections() {
        let end = center + vec2(dx as f32, dy as f32) * rect.width() * 0.5;
        painter.line_segment([center, end], Stroke::new(width, color));
    }
    painter.circle_filled(center, width * 0.65, color);
}
