//! Active layer and visibility controls (PIWO25).
use super::{LayerId, LevelMap, layer_kind_label};
use eframe::egui::{self, Align, Layout, Ui};

/// Reserve the same trailing column in every row, including long layer names.
pub(super) fn show(ui: &mut Ui, map: &LevelMap) -> (Option<LayerId>, Option<(LayerId, bool)>) {
    let mut active = None;
    let mut visibility = None;
    let height = ui.spacing().interact_size.y;
    let column = 68.0;
    let name_width = (ui.available_width() - column - ui.spacing().item_spacing.x).max(height);
    let name_size = egui::vec2(name_width, height);
    let layout = Layout::left_to_right(Align::Center);
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(name_size, layout, |ui| {
            ui.set_min_width(name_width);
            ui.add(egui::Label::new("Aktywna warstwa").truncate());
        });
        ui.label("Widoczna");
    });
    for layer in map.layers() {
        ui.push_id(layer.id(), |ui| {
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(name_size, layout, |ui| {
                    ui.set_min_width(name_width);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                    if ui
                        .radio(map.active_layer_id() == layer.id(), layer.name())
                        .on_hover_text(format!(
                            "{} (warstwa {})",
                            layer.name(),
                            layer_kind_label(layer.kind())
                        ))
                        .clicked()
                    {
                        active = Some(layer.id());
                    }
                });
                let mut visible = layer.is_visible();
                ui.add_space((column - height) / 2.0);
                if ui
                    .add(egui::Checkbox::without_text(&mut visible))
                    .on_hover_text(format!("Pokaż lub ukryj warstwę „{}”", layer.name()))
                    .changed()
                {
                    visibility = Some((layer.id(), visible));
                }
            });
        });
    }
    if !map.active_layer().is_visible() {
        ui.colored_label(ui.visuals().warn_fg_color, "Aktywna warstwa jest ukryta. Włącz jej widoczność lub wybierz inną warstwę, aby edytować.");
    }
    (active, visibility)
}

#[cfg(test)]
mod tests {
    use crate::{PiwoApp, TerrainType, Tool};
    use eframe::egui;

    #[test]
    fn visibility_column_tracks_both_layer_names_at_different_widths() {
        for width in [190.0, 254.0, 360.0] {
            let ctx = egui::Context::default();
            let mut app = PiwoApp::new();
            app.session.create_new_map(4, 4).unwrap();
            let map = app.session.current_map().unwrap();
            let frame = |events| {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 300.),
                    )),
                    events,
                    ..Default::default()
                };
                let mut changed = None;
                let mut out = ctx.run_ui(input, |ui| {
                    changed = super::show(ui, map).1;
                });
                out.textures_delta.clear();
                let labels = out
                    .shapes
                    .into_iter()
                    .filter_map(|s| match s.shape {
                        egui::Shape::Text(t) => {
                            Some((t.galley.text().to_owned(), t.pos + t.galley.size() * 0.5))
                        }
                        _ => None,
                    })
                    .collect::<std::collections::BTreeMap<_, _>>();
                (labels, changed)
            };
            let (labels, _) = frame(vec![]);
            let x = labels["Widoczna"].x;
            assert!(x < width);
            for layer in map.layers() {
                let pos = egui::pos2(x, labels[layer.name()].y);
                frame(vec![egui::Event::PointerMoved(pos)]);
                let button = |pressed| egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                };
                frame(vec![button(true)]);
                assert_eq!(frame(vec![button(false)]).1, Some((layer.id(), false)));
            }
        }
    }

    #[test]
    fn hidden_layer_rejects_brush_and_eraser_until_shown() {
        let mut app = PiwoApp::new();
        app.session.create_new_map(4, 4).unwrap();
        app.session
            .set_active_tool(Tool::TerrainBrush(TerrainType::Rock));
        app.apply_tool_at(0, 0);
        let id = app.session.current_map().unwrap().active_layer_id();
        app.session.set_layer_visibility(id, false).unwrap();
        let hidden = app.session.current_map().unwrap().clone();
        app.apply_tool_at(1, 1);
        app.session.set_active_tool(Tool::Eraser);
        app.apply_tool_at(0, 0);
        assert_eq!(app.session.current_map(), Some(&hidden));
        app.session.set_layer_visibility(id, true).unwrap();
        app.apply_tool_at(0, 0);
        assert!(!app.session.current_map().unwrap().is_terrain_occupied(0, 0));
    }
}
