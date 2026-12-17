//! Binarka GUI (eframe/egui). Tylko wywołuje `piwo-app` i rysuje stan.
//!
//! Zakres: narzędzia edycji (Terrain Brush, Object Brush, Eraser) na aktywnej warstwie
//! oraz import obrazu do **Structure** z podglądem maski (PIWO01, PIWO23, PIWO24, PIWO28).

#![forbid(unsafe_code)]

use std::path::PathBuf;

use eframe::egui;
use piwo_app::{
    Dimensions, Editor, Foreground, ImageSelection, ImportSettings, LayerKind, ObjectType,
    PlacedElement, Position, RgbImage, Structure, StructureParams, TerrainType, Threshold, Tool,
};

const CELL_SIZE: f32 = 24.0;
const PREVIEW_SIZE: f32 = 280.0;
const MAP_WIDTH: u32 = 32;
const MAP_HEIGHT: u32 = 20;

fn main() -> anyhow::Result<()> {
    let dimensions = Dimensions::new(MAP_WIDTH, MAP_HEIGHT)
        .map_err(|err| anyhow::anyhow!("niepoprawne wymiary mapy: {err}"))?;
    let app = PiwoApp::new(dimensions);
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "PIWO Level Map",
        native_options,
        Box::new(move |_cc| Ok(Box::new(app))),
    )
    .map_err(|err| anyhow::anyhow!("nie udało się uruchomić okna: {err}"))
}

/// Komunikat dla użytkownika: sukces albo czytelny błąd.
enum Status {
    Info(String),
    Error(String),
}

/// Stan panelu importu obrazu.
struct ImportPanel {
    path: Option<PathBuf>,
    image: Option<RgbImage>,
    use_selection: bool,
    selection: ImageSelection,
    median_filter: bool,
    otsu: bool,
    fixed_threshold: u8,
    dark_foreground: bool,
    scale: u32,
    anchor: (u32, u32),
    preview: Option<(piwo_app::BinaryMask, egui::TextureHandle)>,
    structure: Option<Structure>,
}

impl Default for ImportPanel {
    fn default() -> Self {
        Self {
            path: None,
            image: None,
            use_selection: false,
            selection: ImageSelection {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
            },
            median_filter: false,
            otsu: true,
            fixed_threshold: 128,
            dark_foreground: true,
            scale: 1,
            anchor: (0, 0),
            preview: None,
            structure: None,
        }
    }
}

impl ImportPanel {
    fn settings(&self) -> ImportSettings {
        let mut settings = ImportSettings::default();
        settings.preprocessing.median_filter = self.median_filter;
        settings.segmentation.threshold = if self.otsu {
            Threshold::Otsu
        } else {
            Threshold::Fixed(self.fixed_threshold)
        };
        settings.segmentation.foreground = if self.dark_foreground {
            Foreground::Dark
        } else {
            Foreground::Light
        };
        settings
    }
}

struct PiwoApp {
    editor: Editor,
    import: ImportPanel,
    status: Option<Status>,
}

impl PiwoApp {
    fn new(dimensions: Dimensions) -> Self {
        Self {
            editor: Editor::new(dimensions),
            import: ImportPanel::default(),
            status: None,
        }
    }

    fn tools_ui(&mut self, ui: &mut egui::Ui) {
        ui.label("Narzędzie:");
        let mut tools: Vec<(String, Tool)> = TerrainType::ALL
            .iter()
            .map(|&t| (format!("Teren: {t:?}"), Tool::TerrainBrush(t)))
            .collect();
        tools.extend(
            ObjectType::ALL
                .iter()
                .map(|&o| (format!("Obiekt: {o:?}"), Tool::ObjectBrush(o))),
        );
        tools.push(("Gumka".to_owned(), Tool::Eraser));
        ui.horizontal_wrapped(|ui| {
            for (label, tool) in tools {
                if ui
                    .selectable_label(self.editor.active_tool() == tool, label)
                    .clicked()
                {
                    self.editor.set_active_tool(tool);
                }
            }
        });
        ui.label("Aktywna warstwa:");
        ui.horizontal(|ui| {
            let layers: Vec<_> = self
                .editor
                .map()
                .layers()
                .iter()
                .map(|l| (l.id(), l.kind()))
                .collect();
            for (id, kind) in layers {
                let name = match kind {
                    LayerKind::Terrain => "Teren",
                    LayerKind::GameplayObject => "Obiekty",
                };
                if ui
                    .selectable_label(self.editor.active_layer() == id, name)
                    .clicked()
                {
                    self.editor.set_active_layer(id);
                }
            }
        });
    }

    fn grid_ui(&mut self, ui: &mut egui::Ui) {
        let dimensions = self.editor.map().dimensions();
        let size = egui::vec2(
            dimensions.width() as f32 * CELL_SIZE,
            dimensions.height() as f32 * CELL_SIZE,
        );
        egui::ScrollArea::both()
            .max_height(CELL_SIZE * 14.0)
            .show(ui, |ui| {
                let (response, painter) = ui.allocate_painter(size, egui::Sense::click_and_drag());
                let origin = response.rect.min;
                painter.rect_filled(response.rect, 0.0, egui::Color32::from_gray(30));

                let line = egui::Stroke::new(1.0, egui::Color32::from_gray(55));
                for x in 0..=dimensions.width() {
                    let px = origin.x + x as f32 * CELL_SIZE;
                    painter.line_segment(
                        [egui::pos2(px, origin.y), egui::pos2(px, origin.y + size.y)],
                        line,
                    );
                }
                for y in 0..=dimensions.height() {
                    let py = origin.y + y as f32 * CELL_SIZE;
                    painter.line_segment(
                        [egui::pos2(origin.x, py), egui::pos2(origin.x + size.x, py)],
                        line,
                    );
                }

                for layer in self.editor.map().layers().iter().filter(|l| l.is_visible()) {
                    for (position, element) in layer.elements() {
                        let min = egui::pos2(
                            origin.x + position.x as f32 * CELL_SIZE,
                            origin.y + position.y as f32 * CELL_SIZE,
                        );
                        let rect = egui::Rect::from_min_size(min, egui::vec2(CELL_SIZE, CELL_SIZE));
                        match element {
                            PlacedElement::Terrain(t) => {
                                let color = match t.terrain_type {
                                    TerrainType::Rock => egui::Color32::from_rgb(130, 130, 140),
                                    TerrainType::Soil => egui::Color32::from_rgb(140, 100, 60),
                                };
                                painter.rect_filled(rect.shrink(1.0), 0.0, color);
                            }
                            PlacedElement::Gameplay(g) => {
                                let color = match g.object_type {
                                    ObjectType::Start => egui::Color32::from_rgb(60, 200, 90),
                                    ObjectType::Exit => egui::Color32::from_rgb(220, 70, 70),
                                    ObjectType::Key => egui::Color32::from_rgb(230, 200, 50),
                                    ObjectType::Enemy => egui::Color32::from_rgb(170, 90, 220),
                                };
                                painter.circle_filled(rect.center(), CELL_SIZE * 0.35, color);
                            }
                        }
                    }
                }

                if (response.clicked() || response.dragged())
                    && let Some(pointer) = response.interact_pointer_pos()
                {
                    let local = pointer - origin;
                    let position = Position::new(
                        (local.x / CELL_SIZE).floor() as i32,
                        (local.y / CELL_SIZE).floor() as i32,
                    );
                    match self.editor.apply_tool(position) {
                        Ok(_) => self.status = None,
                        Err(err) => self.status = Some(Status::Error(err.to_string())),
                    }
                }
            });
    }

    fn import_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Import obrazu do struktury");
        ui.horizontal(|ui| {
            if ui.button("Wybierz obraz…").clicked() {
                self.pick_image();
            }
            match &self.import.path {
                Some(path) => ui.label(path.display().to_string()),
                None => ui.label("nie wybrano pliku"),
            };
        });
        let Some((width, height)) = self
            .import
            .image
            .as_ref()
            .map(|img| (img.width(), img.height()))
        else {
            return;
        };
        ui.label(format!("Obraz: {width}×{height} px"));

        ui.checkbox(&mut self.import.use_selection, "Tylko zaznaczony fragment");
        if self.import.use_selection {
            let s = &mut self.import.selection;
            ui.horizontal(|ui| {
                ui.label("x");
                ui.add(egui::DragValue::new(&mut s.x));
                ui.label("y");
                ui.add(egui::DragValue::new(&mut s.y));
                ui.label("szer.");
                ui.add(egui::DragValue::new(&mut s.width));
                ui.label("wys.");
                ui.add(egui::DragValue::new(&mut s.height));
            });
        }
        ui.checkbox(&mut self.import.median_filter, "Filtr medianowy 3×3");
        ui.checkbox(&mut self.import.otsu, "Próg Otsu");
        if !self.import.otsu {
            ui.add(egui::DragValue::new(&mut self.import.fixed_threshold).prefix("próg: "));
        }
        ui.radio_value(
            &mut self.import.dark_foreground,
            true,
            "Obiekt ciemny na jasnym tle",
        );
        ui.radio_value(
            &mut self.import.dark_foreground,
            false,
            "Obiekt jasny na ciemnym tle",
        );

        if ui.button("Podgląd maski").clicked() {
            self.refresh_preview(ui.ctx());
        }
        if let Some((mask, texture)) = &self.import.preview {
            let scale =
                (PREVIEW_SIZE / mask.width() as f32).min(PREVIEW_SIZE / mask.height() as f32);
            let size = egui::vec2(mask.width() as f32 * scale, mask.height() as f32 * scale);
            ui.image(egui::load::SizedTexture::new(texture.id(), size));
            ui.label(format!(
                "Maska {}×{}, jedynek: {}",
                mask.width(),
                mask.height(),
                mask.count_ones()
            ));

            ui.horizontal(|ui| {
                ui.label("piksele na komórkę");
                ui.add(egui::DragValue::new(&mut self.import.scale).range(1..=256));
                ui.label("kotwica x");
                ui.add(egui::DragValue::new(&mut self.import.anchor.0));
                ui.label("y");
                ui.add(egui::DragValue::new(&mut self.import.anchor.1));
            });
            if ui.button("Potwierdź i utwórz strukturę").clicked() {
                self.create_structure();
            }
        }
        if let Some(structure) = &self.import.structure {
            ui.label(format!(
                "Gotowa struktura: {} elementów (wstawianie do mapy: PIWO16)",
                structure.elements().len()
            ));
        }
    }

    fn pick_image(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Obraz", &["png", "jpg", "jpeg"])
            .pick_file()
        else {
            return;
        };
        match piwo_app::load_image(&path) {
            Ok(image) => {
                self.import.selection = ImageSelection {
                    x: 0,
                    y: 0,
                    width: image.width(),
                    height: image.height(),
                };
                self.import.image = Some(image);
                self.import.path = Some(path);
                self.import.preview = None;
                self.import.structure = None;
                self.status = None;
            }
            Err(err) => self.status = Some(Status::Error(err.to_string())),
        }
    }

    fn refresh_preview(&mut self, ctx: &egui::Context) {
        let Some(image) = &self.import.image else {
            return;
        };
        let selection = self.import.use_selection.then_some(self.import.selection);
        match piwo_app::preview_mask(image, selection, &self.import.settings()) {
            Ok(mask) => {
                let pixels: Vec<u8> = mask.data().iter().map(|&v| v * 255).collect();
                let color_image = egui::ColorImage::from_gray(
                    [mask.width() as usize, mask.height() as usize],
                    &pixels,
                );
                let texture =
                    ctx.load_texture("import-mask", color_image, egui::TextureOptions::NEAREST);
                self.import.preview = Some((mask, texture));
                self.import.structure = None;
                self.status = None;
            }
            Err(err) => {
                self.import.preview = None;
                self.status = Some(Status::Error(err.to_string()));
            }
        }
    }

    fn create_structure(&mut self) {
        let Some((mask, _)) = &self.import.preview else {
            return;
        };
        let params = StructureParams {
            scale: self.import.scale,
            anchor: self.import.anchor,
            terrain_type: TerrainType::ALL[0],
        };
        match piwo_app::structure_from_mask(mask, &params) {
            Ok(structure) => {
                self.status = Some(Status::Info(format!(
                    "Utworzono strukturę z {} elementów",
                    structure.elements().len()
                )));
                self.import.structure = Some(structure);
            }
            Err(err) => {
                self.import.structure = None;
                self.status = Some(Status::Error(err.to_string()));
            }
        }
    }
}

impl eframe::App for PiwoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("PIWO Level Map");
            self.tools_ui(ui);
            self.grid_ui(ui);
            match &self.status {
                Some(Status::Info(msg)) => {
                    ui.colored_label(egui::Color32::LIGHT_GREEN, msg);
                }
                Some(Status::Error(msg)) => {
                    ui.colored_label(egui::Color32::LIGHT_RED, msg);
                }
                None => {}
            }
            ui.label(format!("Wersja mapy: {}", self.editor.map().version()));
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| self.import_ui(ui));
        });
    }
}
