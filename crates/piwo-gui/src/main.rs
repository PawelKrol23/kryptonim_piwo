//! GUI binary (`eframe`/`egui`). Delegates all logic to `piwo-app` and renders state.

#![forbid(unsafe_code)]

use eframe::egui;
use piwo_app::{
    DEFAULT_MAP_NAME, EditorSession, LayerKind, LevelMap, MAX_DIMENSION, PlacedElement,
};

fn main() -> anyhow::Result<()> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "PIWO – Edytor Level Map",
        native_options,
        Box::new(|_cc| Ok(Box::new(PiwoApp::new()))),
    )
    .map_err(|err| anyhow::anyhow!("nie udało się uruchomić okna: {err}"))
}

#[derive(Debug)]
struct NewDocumentDialog {
    open: bool,
    name_input: String,
    width_input: String,
    height_input: String,
    error_message: Option<String>,
}

impl Default for NewDocumentDialog {
    fn default() -> Self {
        Self {
            open: false,
            name_input: DEFAULT_MAP_NAME.to_owned(),
            width_input: "24".to_owned(),
            height_input: "16".to_owned(),
            error_message: None,
        }
    }
}

impl NewDocumentDialog {
    fn open_fresh(&mut self) {
        self.open = true;
        self.error_message = None;
    }
}

#[derive(Default)]
struct PiwoApp {
    session: EditorSession,
    new_doc_dialog: NewDocumentDialog,
    status_message: Option<String>,
}

impl PiwoApp {
    fn new() -> Self {
        Self::default()
    }

    fn render_top_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top_toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Nowa mapa…").clicked() {
                    self.new_doc_dialog.open_fresh();
                }

                ui.separator();

                if let Some(map) = self.session.current_map() {
                    let dims = map.dimensions();
                    ui.label(format!(
                        "Mapa: {} | Wymiary: {} × {} | Wersja: v{} | Aktywna warstwa: {}",
                        map.name(),
                        dims.width(),
                        dims.height(),
                        map.version(),
                        map.active_layer().name(),
                    ));
                } else {
                    ui.weak("Brak otwartego dokumentu");
                }

                if let Some(ref msg) = self.status_message {
                    ui.separator();
                    ui.weak(msg);
                }
            });
        });
    }

    fn render_side_panel(&self, ui: &mut egui::Ui) {
        let Some(map) = self.session.current_map() else {
            return;
        };

        egui::Panel::left("document_sidebar")
            .resizable(true)
            .default_size(230.0)
            .show(ui, |ui| {
                ui.heading("Dokument");
                let dims = map.dimensions();
                egui::Grid::new("doc_metadata_grid")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .show(ui, |ui| {
                        ui.label("Nazwa:");
                        ui.strong(map.name());
                        ui.end_row();

                        ui.label("Wymiary:");
                        ui.label(format!("{} × {}", dims.width(), dims.height()));
                        ui.end_row();

                        ui.label("Liczba komórek:");
                        ui.label(dims.cell_count().to_string());
                        ui.end_row();

                        ui.label("Wersja:");
                        ui.label(format!("v{}", map.version()));
                        ui.end_row();
                    });

                ui.separator();
                ui.heading("Warstwy");

                for layer in map.layers() {
                    let is_active = layer.id() == map.active_layer_id();
                    let kind_label = match layer.kind() {
                        LayerKind::Terrain => "Teren",
                        LayerKind::GameplayObject => "Obiekty rozgrywki",
                    };
                    let vis_label = if layer.is_visible() {
                        "widoczna"
                    } else {
                        "ukryta"
                    };
                    let marker = if is_active { "▶ " } else { "  " };
                    ui.label(format!(
                        "{}{} ({}, {})",
                        marker,
                        layer.name(),
                        kind_label,
                        vis_label
                    ));
                }
            });
    }

    fn render_central_canvas(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(map) = self.session.current_map() {
                render_level_map_grid(ui, map);
            } else {
                ui.vertical_centered(|ui| {
                    ui.add_space(80.0);
                    ui.heading("PIWO – Edytor Level Map");
                    ui.add_space(8.0);
                    ui.label(
                        "Utwórz nowy dokument Level Map, aby rozpocząć projektowanie poziomu.",
                    );
                    ui.add_space(16.0);
                    if ui.button("Nowa mapa…").clicked() {
                        self.new_doc_dialog.open_fresh();
                    }
                });
            }
        });
    }

    fn render_new_document_dialog(&mut self, ctx: &egui::Context) {
        if !self.new_doc_dialog.open {
            return;
        }

        let has_existing_map = self.session.current_map().is_some();
        let mut should_submit = false;
        let mut should_close = false;

        egui::Window::new("Nowa mapa")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                egui::Grid::new("new_map_form_grid")
                    .num_columns(2)
                    .spacing([12.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("Nazwa mapy:");
                        ui.text_edit_singleline(&mut self.new_doc_dialog.name_input);
                        ui.end_row();

                        ui.label("Szerokość (komórki):");
                        let w_resp = ui.text_edit_singleline(&mut self.new_doc_dialog.width_input);
                        if w_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            should_submit = true;
                        }
                        ui.end_row();

                        ui.label("Wysokość (komórki):");
                        let h_resp = ui.text_edit_singleline(&mut self.new_doc_dialog.height_input);
                        if h_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            should_submit = true;
                        }
                        ui.end_row();
                    });

                ui.add_space(6.0);
                ui.weak(format!(
                    "Wymiary muszą być dodatnimi liczbami całkowitymi (1..={MAX_DIMENSION})."
                ));

                if let Some(ref err_msg) = self.new_doc_dialog.error_message {
                    ui.add_space(6.0);
                    ui.colored_label(egui::Color32::from_rgb(220, 70, 70), err_msg);
                    if has_existing_map {
                        ui.weak("Bieżący dokument nie został nadpisany.");
                    }
                }

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("Utwórz").clicked() {
                        should_submit = true;
                    }
                    if ui.button("Anuluj").clicked() {
                        should_close = true;
                    }
                });
            });

        if should_submit {
            self.submit_new_document();
        } else if should_close {
            self.new_doc_dialog.error_message = None;
            self.new_doc_dialog.open = false;
        }
    }

    fn submit_new_document(&mut self) {
        match self.session.create_new_map_from_text(
            &self.new_doc_dialog.name_input,
            &self.new_doc_dialog.width_input,
            &self.new_doc_dialog.height_input,
        ) {
            Ok(_) => {
                if let Some(map) = self.session.current_map() {
                    let dims = map.dimensions();
                    self.status_message = Some(format!(
                        "Utworzono pustą mapę „{}” ({} × {}).",
                        map.name(),
                        dims.width(),
                        dims.height()
                    ));
                }
                self.new_doc_dialog.error_message = None;
                self.new_doc_dialog.open = false;
            }
            Err(err) => {
                self.new_doc_dialog.error_message = Some(err.to_string());
            }
        }
    }
}

impl eframe::App for PiwoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.render_top_bar(ui);
        self.render_side_panel(ui);
        self.render_central_canvas(ui);
        self.render_new_document_dialog(&ctx);
    }
}

fn render_level_map_grid(ui: &mut egui::Ui, map: &LevelMap) {
    let dims = map.dimensions();
    let width_f = dims.width() as f32;
    let height_f = dims.height() as f32;

    let available = (ui.available_size() - egui::vec2(24.0, 32.0)).max(egui::vec2(64.0, 64.0));
    let fit_cell = (available.x / width_f).min(available.y / height_f);
    let max_canvas_cell = (2048.0 / width_f.max(height_f)).min(36.0);
    let cell_px = fit_cell.clamp(max_canvas_cell.min(12.0), 36.0);

    let grid_pixel_size = egui::vec2(width_f * cell_px, height_f * cell_px);

    egui::ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let (response, painter) = ui.allocate_painter(grid_pixel_size, egui::Sense::hover());
            let rect = response.rect;

            // Grid background
            painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(30, 34, 40));

            // Draw occupied cells on visible layers when cell size allows distinct blocks
            if cell_px >= 2.0 {
                for layer in map.layers() {
                    if !layer.is_visible() {
                        continue;
                    }
                    let cells = layer.grid().cells();
                    let w = dims.width() as usize;
                    for (idx, cell) in cells.iter().enumerate() {
                        let Some(element) = cell.element() else {
                            continue;
                        };
                        let x = (idx % w) as f32;
                        let y = (idx / w) as f32;
                        let cell_rect = egui::Rect::from_min_size(
                            rect.min + egui::vec2(x * cell_px, y * cell_px),
                            egui::vec2(cell_px, cell_px),
                        );
                        let fill = match element {
                            PlacedElement::Terrain(_) => egui::Color32::from_rgb(110, 145, 95),
                            PlacedElement::GameplayObject(_) => {
                                egui::Color32::from_rgb(220, 175, 65)
                            }
                        };
                        painter.rect_filled(cell_rect, 0.0, fill);
                    }
                }
            }

            // Internal grid lines (skipped when zoomed out on very large grids)
            if cell_px >= 6.0 {
                let line_stroke =
                    egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(80, 90, 105, 110));
                for col in 1..dims.width() {
                    let x = rect.min.x + (col as f32) * cell_px;
                    painter.line_segment(
                        [egui::pos2(x, rect.min.y), egui::pos2(x, rect.max.y)],
                        line_stroke,
                    );
                }
                for row in 1..dims.height() {
                    let y = rect.min.y + (row as f32) * cell_px;
                    painter.line_segment(
                        [egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)],
                        line_stroke,
                    );
                }
            }

            // Outer boundary of Dimensions
            painter.rect_stroke(
                rect,
                0.0,
                egui::Stroke::new(1.5, egui::Color32::from_rgb(140, 155, 175)),
                egui::StrokeKind::Inside,
            );

            // Hovered cell coordinate readout
            if let Some(pointer_pos) = response.hover_pos()
                && rect.contains(pointer_pos)
            {
                let rel = pointer_pos - rect.min;
                let cx = ((rel.x / cell_px).floor() as u32).min(dims.width() - 1);
                let cy = ((rel.y / cell_px).floor() as u32).min(dims.height() - 1);
                response.on_hover_text(format!("Komórka ({cx}, {cy})"));
            }
        });
}

#[cfg(test)]
mod tests {
    use piwo_app::TerrainElement;

    use super::*;

    #[test]
    fn dialog_submission_creates_document_and_preserves_work_on_invalid_input() {
        let mut app = PiwoApp::new();
        app.new_doc_dialog.open_fresh();
        app.new_doc_dialog.name_input = "Poziom 1".to_owned();
        app.new_doc_dialog.width_input = "16".to_owned();
        app.new_doc_dialog.height_input = "12".to_owned();
        app.submit_new_document();

        assert!(!app.new_doc_dialog.open);
        assert!(app.new_doc_dialog.error_message.is_none());
        app.session
            .set_cell_on_active_layer(
                0,
                0,
                Some(PlacedElement::Terrain(TerrainElement::new("rock"))),
            )
            .unwrap();
        let saved_id = app.session.current_map().unwrap().id();

        // Now try submitting invalid dimensions via the dialog
        app.new_doc_dialog.open_fresh();
        app.new_doc_dialog.width_input = "-4".to_owned();
        app.new_doc_dialog.height_input = "10".to_owned();
        app.submit_new_document();

        assert!(app.new_doc_dialog.open);
        assert!(app.new_doc_dialog.error_message.is_some());
        let map = app.session.current_map().unwrap();
        assert_eq!(map.id(), saved_id);
        assert!(!map.is_empty());
    }
}
