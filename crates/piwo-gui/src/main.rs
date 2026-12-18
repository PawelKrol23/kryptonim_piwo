//! GUI binary (`eframe`/`egui`). Delegates all logic to `piwo-app` and renders state.
//!
//! Covers editing with the Active Tool on the active `Layer` (`PIWO23`, `PIWO24`, `PIWO28`),
//! saving and opening `LevelMap` files (`PIWO13`), image import into a `Structure` with a mask
//! preview (`PIWO01`), and mask analysis.

#![forbid(unsafe_code)]

mod terrain_variants;

use std::path::{Path, PathBuf};

mod layer_panel;
mod map_library_window;
mod thinning_comparison_window;

use eframe::egui;
use piwo_app::{
    AnalysisResult, BinaryMask, CellChange, DEFAULT_MAP_NAME, EditorSession, FeaturePointCategory,
    Foreground, ImageSelection, ImportSettings, LayerId, LayerKind, LevelMap, MAX_DIMENSION,
    MAX_FILTER_RADIUS, MIN_FILTER_RADIUS, MaskFilter, MaskFilterKind, MaskPolarity, ObjectType,
    PlacedElement, PreprocessingComparison, PreprocessingExample, RgbImage, Selection, Structure,
    StructureParams, TerrainType, Threshold, Tool, describe_preprocessing,
    format_mask_zero_one_matrix, layer_kind_label, mask_filter_kind_label, object_type_label,
    terrain_type_label, tool_label,
};

/// Maximum cell count rendered as full text `0`/`1` digits at once before cropping text preview.
const MAX_FULL_TEXT_PREVIEW_CELLS: usize = 4096;

/// Longer side of the import mask preview, in points.
const IMPORT_PREVIEW_SIZE: f32 = 280.0;

fn main() -> anyhow::Result<()> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "PIWO – Edytor Level Map",
        native_options,
        Box::new(|_cc| Ok(Box::new(PiwoApp::with_default_library()))),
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

#[derive(Debug)]
struct MaskSelectionForm {
    use_subregion: bool,
    x_input: String,
    y_input: String,
    width_input: String,
    height_input: String,
    error_message: Option<String>,
}

impl Default for MaskSelectionForm {
    fn default() -> Self {
        Self {
            use_subregion: false,
            x_input: "0".to_owned(),
            y_input: "0".to_owned(),
            width_input: "8".to_owned(),
            height_input: "8".to_owned(),
            error_message: None,
        }
    }
}

impl MaskSelectionForm {
    fn reset_for_map(&mut self, map: &LevelMap) {
        let dims = map.dimensions();
        self.use_subregion = false;
        self.x_input = "0".to_owned();
        self.y_input = "0".to_owned();
        self.width_input = dims.width().min(8).to_string();
        self.height_input = dims.height().min(8).to_string();
        self.error_message = None;
    }
}

/// GUI state of the mask `Preprocessing` controls (`PIWO05`).
#[derive(Debug, Clone, Copy)]
struct PreprocessingForm {
    enabled: bool,
    kind: MaskFilterKind,
    radius: u32,
}

impl Default for PreprocessingForm {
    fn default() -> Self {
        Self {
            enabled: false,
            kind: MaskFilterKind::Median,
            radius: MIN_FILTER_RADIUS,
        }
    }
}

impl PreprocessingForm {
    /// Steps passed to the session; empty when filtering is disabled.
    fn steps(self) -> Vec<MaskFilter> {
        if !self.enabled {
            return Vec::new();
        }
        MaskFilter::new(self.kind, self.radius)
            .map(|filter| vec![filter])
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy)]
struct OverlayVisibility {
    show_terrain_connections: bool,
    show_variant_details: bool,
    show_skeleton: bool,
    show_feature_points: bool,
    show_preprocessing_changes: bool,
}

impl Default for OverlayVisibility {
    fn default() -> Self {
        Self {
            show_terrain_connections: false,
            show_variant_details: false,
            show_skeleton: true,
            show_feature_points: true,
            show_preprocessing_changes: true,
        }
    }
}

/// Outcome of the last import step shown in the import window.
enum ImportFeedback {
    Info(String),
    Error(String),
}

/// GUI state of the image import window (`PIWO01`).
struct ImportPanel {
    open: bool,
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
    preview: Option<(BinaryMask, egui::TextureHandle)>,
    structure: Option<Structure>,
    feedback: Option<ImportFeedback>,
}

impl Default for ImportPanel {
    fn default() -> Self {
        Self {
            open: false,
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
            feedback: None,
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

    /// Replaces the source image and resets results computed for the previous one.
    fn set_image(&mut self, path: Option<PathBuf>, image: RgbImage) {
        self.selection = ImageSelection {
            x: 0,
            y: 0,
            width: image.width(),
            height: image.height(),
        };
        self.image = Some(image);
        self.path = path;
        self.preview = None;
        self.structure = None;
        self.feedback = None;
    }

    /// Segments the image (or the selected fragment) and uploads the mask preview texture.
    fn refresh_preview(&mut self, ctx: &egui::Context) {
        let Some(image) = &self.image else {
            return;
        };
        let selection = self.use_selection.then_some(self.selection);
        match piwo_app::preview_mask(image, selection, &self.settings()) {
            Ok(mask) => {
                let pixels: Vec<u8> = mask.values().iter().map(|&v| v * 255).collect();
                let color_image = egui::ColorImage::from_gray(
                    [mask.width() as usize, mask.height() as usize],
                    &pixels,
                );
                let texture =
                    ctx.load_texture("import-mask", color_image, egui::TextureOptions::NEAREST);
                self.preview = Some((mask, texture));
                self.structure = None;
                self.feedback = None;
            }
            Err(err) => {
                self.preview = None;
                self.feedback = Some(ImportFeedback::Error(err.to_string()));
            }
        }
    }

    /// Creates a `Structure` from the previewed mask with the explicit scale and anchor.
    fn create_structure(&mut self) {
        let Some((mask, _)) = &self.preview else {
            return;
        };
        let params = StructureParams {
            scale: self.scale,
            anchor: self.anchor,
            terrain_type: TerrainType::ALL[0],
        };
        match piwo_app::structure_from_mask(mask, &params) {
            Ok(structure) => {
                self.feedback = Some(ImportFeedback::Info(format!(
                    "Utworzono strukturę z {} elementów.",
                    structure.elements().len()
                )));
                self.structure = Some(structure);
            }
            Err(err) => {
                self.structure = None;
                self.feedback = Some(ImportFeedback::Error(err.to_string()));
            }
        }
    }
}

mod free_space;

struct PiwoApp {
    free_space: Option<piwo_app::FreeSpaceAnalysis>,
    session: EditorSession,
    new_doc_dialog: NewDocumentDialog,
    selection_form: MaskSelectionForm,
    preprocessing_form: PreprocessingForm,
    preprocessing_error: Option<String>,
    show_analysis_panel: bool,
    overlays: OverlayVisibility,
    import: ImportPanel,
    status_message: Option<String>,
    thinning_comparison: thinning_comparison_window::ThinningComparisonWindow,
    library: Option<piwo_app::MapLibrary>,
    library_error: Option<String>,
    library_window: map_library_window::LibraryWindow,
}

impl Default for PiwoApp {
    fn default() -> Self {
        Self {
            free_space: None,
            session: EditorSession::new(),
            new_doc_dialog: NewDocumentDialog::default(),
            selection_form: MaskSelectionForm::default(),
            preprocessing_form: PreprocessingForm::default(),
            preprocessing_error: None,
            show_analysis_panel: true,
            overlays: OverlayVisibility::default(),
            import: ImportPanel::default(),
            status_message: None,
            thinning_comparison: thinning_comparison_window::ThinningComparisonWindow::default(),
            library: None,
            library_error: None,
            library_window: map_library_window::LibraryWindow::default(),
        }
    }
}

impl PiwoApp {
    fn new() -> Self {
        Self::default()
    }

    /// Application with the Map Library stored in the user's data directory.
    fn with_default_library() -> Self {
        let mut app = Self::new();
        match piwo_app::MapLibrary::default_index_path() {
            Some(path) => app.load_library(&path),
            None => {
                app.library_error = Some(
                    "Brak katalogu danych użytkownika: biblioteka map jest niedostępna.".to_owned(),
                );
            }
        }
        app
    }

    /// Loads the Map Library index from `path`; an error is shown in the library window.
    fn load_library(&mut self, path: &Path) {
        match piwo_app::MapLibrary::load(path) {
            Ok(library) => {
                self.library = Some(library);
                self.library_error = None;
            }
            Err(err) => {
                self.library = None;
                self.library_error = Some(err.to_string());
            }
        }
    }

    fn handle_library_action(&mut self, action: map_library_window::LibraryAction) {
        match action {
            map_library_window::LibraryAction::Open(path) => self.open_map_from(&path),
            map_library_window::LibraryAction::Remove(path) => {
                if let Some(library) = &mut self.library {
                    self.library_error = library.remove(&path).err().map(|err| err.to_string());
                }
            }
        }
    }

    fn open_preprocessing_example(&mut self, example: PreprocessingExample) {
        match self.session.open_preprocessing_example(example) {
            Ok(_) => {
                if let Some(map) = self.session.current_map() {
                    self.selection_form.reset_for_map(map);
                    self.status_message = Some(format!("Otwarto „{}”.", map.name()));
                }
            }
            Err(err) => {
                self.status_message = Some(err.to_string());
            }
        }
    }

    /// Recomputes the before/after `Preprocessing` comparison when the mask or steps changed.
    fn refresh_preprocessing_comparison(&mut self) {
        if self.session.current_map().is_none() {
            self.preprocessing_error = None;
            return;
        }
        self.preprocessing_error = self
            .session
            .refresh_preprocessing_comparison()
            .err()
            .map(|err| err.to_string());
    }

    fn trigger_occupied_terrain_analysis(&mut self) {
        match self.session.run_occupied_terrain_analysis() {
            Ok(res) => {
                self.status_message = Some(format!(
                    "Obliczono analizę terenu: {} px szkieletu, {} pkt charakterystycznych.",
                    res.skeleton.pixel_count(),
                    res.feature_points.len()
                ));
                self.show_analysis_panel = true;
            }
            Err(err) => {
                self.status_message = Some(err.to_string());
            }
        }
    }

    fn trigger_current_source_analysis(&mut self) {
        match self.session.run_current_analysis() {
            Ok(res) => {
                self.status_message = Some(format!(
                    "Obliczono analizę maski: {} px szkieletu, {} pkt charakterystycznych.",
                    res.skeleton.pixel_count(),
                    res.feature_points.len()
                ));
                self.show_analysis_panel = true;
            }
            Err(err) => {
                self.status_message = Some(err.to_string());
            }
        }
    }

    /// Applies the Active Tool to a clicked cell; an invalid edit only shows a message.
    fn apply_tool_at(&mut self, x: i64, y: i64) {
        if self
            .session
            .current_map()
            .is_some_and(|map| !map.active_layer().is_visible())
        {
            return;
        }
        match self.session.apply_active_tool(x, y) {
            Ok(Some(_)) => self.status_message = None,
            Ok(None) => {}
            Err(err) => self.status_message = Some(err.to_string()),
        }
    }

    /// Opens the `LevelMap` file at `path`; on error the current document stays unchanged.
    fn open_map_from(&mut self, path: &Path) {
        let opened = match &mut self.library {
            Some(library) => library
                .open_map_now(&mut self.session, path)
                .map(|open| open.index_error),
            None => self.session.open_map_file(path).map(|_| None),
        };
        match opened {
            Ok(index_error) => {
                if let Some(map) = self.session.current_map() {
                    self.selection_form.reset_for_map(map);
                    let mut message =
                        format!("Wczytano „{}” z pliku {}.", map.name(), path.display());
                    if let Some(err) = index_error {
                        message.push(' ');
                        message.push_str(&err.to_string());
                    }
                    self.status_message = Some(message);
                }
            }
            Err(err) => {
                let kept = if self.session.current_map().is_some() {
                    " Bieżący dokument nie został zmieniony."
                } else {
                    ""
                };
                self.status_message = Some(format!("{err}{kept}"));
            }
        }
    }

    /// Saves the open `LevelMap` to `path` and reports the outcome in the status bar.
    fn save_map_to(&mut self, path: &Path) {
        self.status_message = Some(match self.session.save_current_map(path) {
            Ok(()) => {
                let mut message = format!("Zapisano mapę do pliku {}.", path.display());
                let name = self.session.current_map().map(|map| map.name().to_owned());
                if let (Some(library), Some(name)) = (&mut self.library, name)
                    && let Err(err) = library.record_saved(path, &name)
                {
                    message.push(' ');
                    message.push_str(&err.to_string());
                }
                message
            }
            Err(err) => err.to_string(),
        });
    }

    fn open_map_with_dialog(&mut self) {
        if let Some(path) = map_file_dialog(self.session.current_file()).pick_file() {
            self.open_map_from(&path);
        }
    }

    /// Saves to the document file; asks for a path when there is none or `save_as` is set.
    fn save_map_with_dialog(&mut self, save_as: bool) {
        let known = self
            .session
            .current_file()
            .filter(|_| !save_as)
            .map(Path::to_path_buf);
        let path = match known {
            Some(path) => path,
            None => {
                let file_name = self.session.current_map().map_or_else(
                    || default_map_file_name(DEFAULT_MAP_NAME),
                    |map| default_map_file_name(map.name()),
                );
                let Some(path) = map_file_dialog(self.session.current_file())
                    .set_file_name(file_name)
                    .save_file()
                else {
                    return;
                };
                path
            }
        };
        self.save_map_to(&path);
    }

    fn render_top_bar(&mut self, ui: &mut egui::Ui) {
        let mut run_terrain = false;
        let mut requested_example = None;
        let mut open_requested = false;
        let mut save_requested = None;
        egui::Panel::top("top_toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Nowa mapa…").clicked() {
                    self.new_doc_dialog.open_fresh();
                }
                if ui.button("Otwórz…").clicked() {
                    open_requested = true;
                }
                let has_map = self.session.current_map().is_some();
                if ui.add_enabled(has_map, egui::Button::new("Zapisz")).clicked() {
                    save_requested = Some(false);
                }
                if ui
                    .add_enabled(has_map, egui::Button::new("Zapisz jako…"))
                    .clicked()
                {
                    save_requested = Some(true);
                }
                ui.menu_button("Przykłady Preprocessing", |ui| {
                    requested_example = example_buttons(ui);
                    if requested_example.is_some() {
                        ui.close();
                    }
                });
                if ui.button("Import obrazu…").clicked() {
                    self.import.open = true;
                }
                if ui.button("Biblioteka map…").clicked() {
                    self.library_window.open = true;
                }

                if self.session.current_map().is_some() {
                    ui.separator();
                    if ui.button("Analizuj zajętość terenu").clicked() {
                        run_terrain = true;
                    }
                    ui.checkbox(&mut self.show_analysis_panel, "Panel maski i analizy");
                }

                ui.separator();

                if let Some(map) = self.session.current_map() {
                    let dims = map.dimensions();
                    let file = self
                        .session
                        .current_file()
                        .and_then(Path::file_name)
                        .map_or_else(
                            || "niezapisany".to_owned(),
                            |name| name.to_string_lossy().into_owned(),
                        );
                    ui.label(format!(
                        "Mapa: {} | Plik: {} | Wymiary: {} × {} | Wersja: v{} | Aktywna warstwa: {} | Narzędzie: {}",
                        map.name(),
                        file,
                        dims.width(),
                        dims.height(),
                        map.version(),
                        map.active_layer().name(),
                        tool_label(self.session.active_tool()),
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

        if let Some(example) = requested_example {
            self.open_preprocessing_example(example);
        } else if run_terrain {
            self.trigger_occupied_terrain_analysis();
        } else if open_requested {
            self.open_map_with_dialog();
        } else if let Some(save_as) = save_requested {
            self.save_map_with_dialog(save_as);
        }
    }

    fn render_side_panel(&mut self, ui: &mut egui::Ui) {
        if self.session.current_map().is_none() {
            return;
        }

        let mut layer_toggles: Vec<(LayerId, bool)> = Vec::new();
        let mut requested_tool = None;
        let mut requested_active_layer = None;
        let mut visibility = None;
        let mut requested_polarity = self.session.mask_source().polarity;
        let mut apply_selection = false;
        let mut clear_selection = false;
        let mut run_terrain = false;
        let mut run_current = false;
        let mut run_free = false;
        let mut compare_thinning = false;

        egui::Panel::left("document_sidebar")
            .resizable(true)
            .default_size(270.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("document_sidebar_scroll")
                    .show(ui, |ui| {
                        if let Some(map) = self.session.current_map() {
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
                            ui.heading("Edycja");
                            let active_tool = self.session.active_tool();
                            requested_tool = render_tool_palette(ui, active_tool);
                            ui.checkbox(
                                &mut self.overlays.show_terrain_connections,
                                "Pokaż połączenia terenu",
                            ).on_hover_text("Pokazuje linie i punkty na polach terenu bez zmiany mapy.");
                            ui.checkbox(
                                &mut self.overlays.show_variant_details,
                                "Pokaż szczegóły wariantu",
                            ).on_hover_text("Najedź na pole terenu, aby zobaczyć jego wariant i sposób obliczenia.");
                            ui.add_space(4.0);
                            (requested_active_layer, visibility) = layer_panel::show(ui, map);
                            if !tool_fits_layer(active_tool, map.active_layer().kind()) {
                                ui.colored_label(
                                    egui::Color32::from_rgb(230, 175, 70),
                                    "To narzędzie nie działa na aktywnej warstwie – wybierz warstwę odpowiedniego rodzaju.",
                                );
                            }

                            ui.separator();
                            ui.heading("Źródło Binary Mask");

                            ui.label("Polaryzacja (Mask Polarity):");
                            ui.radio_value(
                                &mut requested_polarity,
                                MaskPolarity::Terrain,
                                "Teren (1 = teren, 0 = tło)",
                            );
                            ui.radio_value(
                                &mut requested_polarity,
                                MaskPolarity::FreeSpace,
                                "Wolna przestrzeń (1 = wolna)",
                            );

                            ui.add_space(6.0);
                            ui.label("Warstwy w masce (bez obiektów rozgrywki):");
                            let selected_set = &self.session.mask_source().selected_layers;
                            for layer in map.layers() {
                                match layer.kind() {
                                    LayerKind::Terrain => {
                                        let mut checked = selected_set.contains(&layer.id());
                                        let vis_tag =
                                            if layer.is_visible() { "" } else { " [ukryta]" };
                                        let label = format!("{} (Teren){}", layer.name(), vis_tag);
                                        if ui.checkbox(&mut checked, label).changed() {
                                            layer_toggles.push((layer.id(), checked));
                                        }
                                    }
                                    LayerKind::GameplayObject => {
                                        ui.weak(format!("  {} (Obiekty – pomijana)", layer.name()));
                                    }
                                }
                            }
                        }

                        ui.add_space(6.0);
                        ui.separator();
                        ui.label("Obszar analizy (Selection):");
                        if ui
                            .checkbox(
                                &mut self.selection_form.use_subregion,
                                "Ogranicz do wybranego regionu",
                            )
                            .changed()
                        {
                            if self.selection_form.use_subregion {
                                apply_selection = true;
                            } else {
                                clear_selection = true;
                            }
                        }

                        if self.selection_form.use_subregion {
                            egui::Grid::new("mask_selection_grid")
                                .num_columns(2)
                                .spacing([8.0, 4.0])
                                .show(ui, |ui| {
                                    ui.label("Przesunięcie X:");
                                    ui.text_edit_singleline(&mut self.selection_form.x_input);
                                    ui.end_row();

                                    ui.label("Przesunięcie Y:");
                                    ui.text_edit_singleline(&mut self.selection_form.y_input);
                                    ui.end_row();

                                    ui.label("Szerokość:");
                                    ui.text_edit_singleline(&mut self.selection_form.width_input);
                                    ui.end_row();

                                    ui.label("Wysokość:");
                                    ui.text_edit_singleline(&mut self.selection_form.height_input);
                                    ui.end_row();
                                });

                            if ui.button("Zastosuj region").clicked() {
                                apply_selection = true;
                            }

                            if let Some(ref err) = self.selection_form.error_message {
                                ui.colored_label(egui::Color32::from_rgb(220, 70, 70), err);
                            }
                        }

                        ui.add_space(8.0);
                        ui.separator();
                        render_preprocessing_controls(ui, &mut self.preprocessing_form);
                        ui.checkbox(
                            &mut self.overlays.show_preprocessing_changes,
                            "Nakładka zmian Preprocessing",
                        );

                        ui.add_space(8.0);
                        ui.separator();
                        ui.heading("Analiza struktury");
                        if ui.button("Analizuj zajętość terenu").clicked() {
                            run_terrain = true;
                        }
                        if ui.button("Analizuj wolną przestrzeń").on_hover_text(
                            "Wybiera wolną przestrzeń i analizuje ją z bieżącym zaznaczeniem, warstwami i filtrami."
                        ).clicked() {
                            run_free = true;
                        }
                        if self.free_space.as_ref().is_some_and(|job| !job.is_cancelled()) {
                            ui.label("Analizowanie wolnej przestrzeni…");
                        }
                        if ui.button("Analizuj bieżącą maskę").clicked() {
                            run_current = true;
                        }
                        if ui
                            .button("Porównaj metody Thinning…")
                            .on_hover_text("Uruchamia Guo–Hall i metodę sekwencyjną na tej samej bieżącej masce.")
                            .clicked()
                        {
                            compare_thinning = true;
                        }
                        ui.checkbox(&mut self.overlays.show_skeleton, "Nakładka Skeleton");
                        ui.checkbox(
                            &mut self.overlays.show_feature_points,
                            "Nakładka Feature Point",
                        );
                    });
            });

        if let Some(tool) = requested_tool {
            self.session.set_active_tool(tool);
        }
        if let Some((id, visible)) = visibility
            && let Err(err) = self.session.set_layer_visibility(id, visible)
        {
            self.status_message = Some(err.to_string());
        }
        if let Some(layer_id) = requested_active_layer
            && let Err(err) = self.session.set_active_layer(layer_id)
        {
            self.status_message = Some(err.to_string());
        }

        if requested_polarity != self.session.mask_source().polarity {
            self.session.set_mask_polarity(requested_polarity);
        }

        let steps = self.preprocessing_form.steps();
        if steps != self.session.preprocessing() {
            self.session.set_preprocessing(steps);
        }

        for (layer_id, selected) in layer_toggles {
            let _ = self.session.set_layer_selected_for_mask(layer_id, selected);
        }

        if clear_selection {
            self.session.clear_mask_selection();
            self.selection_form.error_message = None;
        } else if apply_selection {
            self.apply_selection_form();
        }

        if run_terrain {
            self.trigger_occupied_terrain_analysis();
        } else if run_free
            || (run_current && self.session.mask_source().polarity == MaskPolarity::FreeSpace)
        {
            self.start_free_space(ui.ctx().clone());
        } else if run_current {
            self.trigger_current_source_analysis();
        }
        if compare_thinning {
            self.run_thinning_comparison();
        }
    }

    fn apply_selection_form(&mut self) {
        match self.session.set_mask_selection_from_text(
            &self.selection_form.x_input,
            &self.selection_form.y_input,
            &self.selection_form.width_input,
            &self.selection_form.height_input,
        ) {
            Ok(_) => {
                self.selection_form.error_message = None;
            }
            Err(err) => {
                self.selection_form.error_message = Some(err.to_string());
            }
        }
    }

    fn render_right_analysis_panel(&self, ui: &mut egui::Ui) {
        if !self.show_analysis_panel || self.session.current_map().is_none() {
            return;
        }

        egui::Panel::right("binary_mask_and_analysis_panel")
            .resizable(true)
            .default_size(340.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("right_analysis_vertical_scroll")
                    .show(ui, |ui| {
                        egui::CollapsingHeader::new("Wynik analizy (Skeleton i Feature Point)")
                            .default_open(true)
                            .show(ui, |ui| {
                                if let Some(result) = self.session.last_analysis() {
                                    render_analysis_result_details(
                                        ui,
                                        result,
                                        self.session.is_last_analysis_current(),
                                    );
                                } else {
                                    ui.weak(
                                        "Brak uruchomionej analizy – kliknij „Analizuj zajętość terenu”.",
                                    );
                                }
                            });

                        ui.separator();

                        egui::CollapsingHeader::new("Porównanie przed / po Preprocessing")
                            .default_open(true)
                            .show(ui, |ui| {
                                if let Some(err) = &self.preprocessing_error {
                                    ui.colored_label(egui::Color32::from_rgb(220, 70, 70), err);
                                } else if let Some(comparison) =
                                    self.session.preprocessing_comparison()
                                {
                                    render_preprocessing_comparison(
                                        ui,
                                        comparison,
                                        self.session.preprocessing(),
                                    );
                                }
                            });

                        ui.separator();

                        egui::CollapsingHeader::new("Podgląd Binary Mask przed Preprocessing (0/1)")
                            .default_open(true)
                            .show(ui, |ui| match self.session.current_binary_mask() {
                                Ok(mask) => {
                                    render_binary_mask_details(
                                        ui,
                                        &mask,
                                        self.session.mask_source().polarity,
                                    );
                                }
                                Err(err) => {
                                    ui.colored_label(
                                        egui::Color32::from_rgb(220, 70, 70),
                                        err.to_string(),
                                    );
                                }
                            });
                    });
            });
    }

    fn render_central_canvas(&mut self, ui: &mut egui::Ui) {
        let mut requested_example = None;
        let mut open_requested = false;
        let mut clicked_cell = None;
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(map) = self.session.current_map() {
                let active_selection = self.session.mask_source().selection;
                let fresh_analysis = if self.session.is_last_analysis_current() {
                    self.session.last_analysis()
                } else {
                    None
                };
                let preprocessing_changes = self.session.preprocessing_comparison();
                clicked_cell = render_level_map_grid(
                    ui,
                    map,
                    active_selection,
                    fresh_analysis,
                    preprocessing_changes,
                    self.overlays,
                );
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
                    if ui.button("Otwórz zapisaną mapę…").clicked() {
                        open_requested = true;
                    }
                    ui.add_space(16.0);
                    ui.label("albo otwórz przykład do porównania Preprocessing:");
                    requested_example = example_buttons(ui);
                });
            }
        });

        if let Some(example) = requested_example {
            self.open_preprocessing_example(example);
        }
        if open_requested {
            self.open_map_with_dialog();
        }
        if let Some(edit) = clicked_cell {
            // Flood Fill acts once per click, not on every cell crossed by a drag.
            let fills = matches!(self.session.active_tool(), Tool::FloodFill(_));
            if edit.stroke_start || !fills {
                self.apply_tool_at(edit.x, edit.y);
            }
        }
    }

    fn render_import_window(&mut self, ctx: &egui::Context) {
        let mut open = self.import.open;
        egui::Window::new("Import obrazu do struktury")
            .open(&mut open)
            .resizable(true)
            .default_width(340.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("import_window_scroll")
                    .show(ui, |ui| self.render_import_controls(ui));
            });
        self.import.open = open;
    }

    fn render_import_controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Wybierz obraz…").clicked() {
                self.pick_image();
            }
            match &self.import.path {
                Some(path) => ui.label(path.display().to_string()),
                None => ui.weak("nie wybrano pliku"),
            };
        });

        if let Some((width, height)) = self
            .import
            .image
            .as_ref()
            .map(|img| (img.width(), img.height()))
        {
            ui.label(format!("Obraz: {width} × {height} px"));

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
                self.import.refresh_preview(ui.ctx());
            }
        }

        if let Some((mask, texture)) = &self.import.preview {
            let scale = (IMPORT_PREVIEW_SIZE / mask.width() as f32)
                .min(IMPORT_PREVIEW_SIZE / mask.height() as f32);
            let size = egui::vec2(mask.width() as f32 * scale, mask.height() as f32 * scale);
            ui.image(egui::load::SizedTexture::new(texture.id(), size));
            ui.label(format!(
                "Maska {} × {}, pikseli obiektu: {}",
                mask.width(),
                mask.height(),
                mask.foreground_count()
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
                self.import.create_structure();
            }
        }

        match &self.import.feedback {
            Some(ImportFeedback::Info(msg)) => {
                ui.colored_label(egui::Color32::from_rgb(90, 200, 120), msg);
            }
            Some(ImportFeedback::Error(msg)) => {
                ui.colored_label(egui::Color32::from_rgb(220, 70, 70), msg);
            }
            None => {}
        }
        if let Some(structure) = &self.import.structure {
            ui.weak(format!(
                "Gotowa struktura: {} elementów (wstawianie do mapy: PIWO16).",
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
            Ok(image) => self.import.set_image(Some(path), image),
            Err(err) => self.import.feedback = Some(ImportFeedback::Error(err.to_string())),
        }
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
                    self.selection_form.reset_for_map(map);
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
        self.poll_free_space();
        self.render_top_bar(ui);
        self.render_side_panel(ui);
        self.refresh_preprocessing_comparison();
        self.render_right_analysis_panel(ui);
        self.render_central_canvas(ui);
        self.render_new_document_dialog(&ctx);
        self.render_import_window(&ctx);
        self.render_thinning_comparison_window(&ctx);
        if let Some(action) = map_library_window::show(
            &ctx,
            &mut self.library_window,
            self.library.as_ref(),
            self.library_error.as_deref(),
            self.session.current_file(),
        ) {
            self.handle_library_action(action);
        }
    }
}

/// File dialog for `LevelMap` JSON files, starting in the folder of the document file.
fn map_file_dialog(current_file: Option<&Path>) -> rfd::FileDialog {
    let dialog = rfd::FileDialog::new().add_filter("Level Map (JSON)", &["json"]);
    match current_file.and_then(Path::parent) {
        Some(folder) => dialog.set_directory(folder),
        None => dialog,
    }
}

/// Suggested file name for a map: its name with characters not allowed in file names
/// replaced by `_`, plus `.json`.
fn default_map_file_name(map_name: &str) -> String {
    let stem: String = map_name
        .trim()
        .chars()
        .map(|ch| {
            if ch.is_control() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
            {
                '_'
            } else {
                ch
            }
        })
        .collect();
    if stem.is_empty() {
        "mapa.json".to_owned()
    } else {
        format!("{stem}.json")
    }
}

fn render_analysis_result_details(ui: &mut egui::Ui, result: &AnalysisResult, is_current: bool) {
    if is_current {
        ui.colored_label(
            egui::Color32::from_rgb(90, 200, 120),
            format!("Aktualny wynik (wersja mapy v{})", result.source_version),
        );
    } else {
        ui.colored_label(
            egui::Color32::from_rgb(230, 175, 70),
            format!(
                "Wynik nieaktualny (policzono dla v{})",
                result.source_version
            ),
        );
    }

    let polarity_label = match result.settings.polarity {
        MaskPolarity::Terrain => "Teren",
        MaskPolarity::FreeSpace => "Wolna przestrzeń",
    };

    egui::Grid::new("analysis_result_summary_grid")
        .num_columns(2)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            ui.label("Polaryzacja:");
            ui.label(polarity_label);
            ui.end_row();

            ui.label("Preprocessing:");
            ui.label(describe_preprocessing(&result.settings.preprocessing_steps));
            ui.end_row();

            ui.label("Metoda Thinning:");
            ui.strong(&result.settings.thinning_method);
            ui.end_row();

            ui.label("Klasyfikacja CN:");
            ui.label(&result.settings.classifier_method);
            ui.end_row();

            ui.label("Piksele Skeleton:");
            ui.strong(result.skeleton.pixel_count().to_string());
            ui.end_row();

            ui.label("Liczba Feature Point:");
            ui.strong(result.feature_points.len().to_string());
            ui.end_row();
        });

    if !result.feature_points.is_empty() {
        ui.add_space(4.0);
        ui.label("Wykryte punkty charakterystyczne:");
        for fp in &result.feature_points {
            let (doc_x, doc_y) = fp.document_coords(result.transform);
            let category_pl = match fp.category {
                FeaturePointCategory::Isolated => "Izolowany",
                FeaturePointCategory::Endpoint => "Zakończenie",
                FeaturePointCategory::PathPoint => "Punkt ścieżki",
                FeaturePointCategory::Bifurcation => "Rozgałęzienie",
                FeaturePointCategory::Crossing => "Skrzyżowanie",
            };
            let boundary_tag = if fp.at_boundary { " [brzeg]" } else { "" };
            ui.monospace(format!(
                "({doc_x}, {doc_y}) | CN={} | {category_pl}{boundary_tag}",
                fp.crossing_number.value()
            ));
        }
    }

    if result.skeleton.mask().values().len() <= MAX_FULL_TEXT_PREVIEW_CELLS {
        ui.add_space(4.0);
        egui::CollapsingHeader::new("Szkielet (ASCII #/.)")
            .default_open(false)
            .show(ui, |ui| {
                egui::ScrollArea::horizontal()
                    .id_salt("skeleton_ascii_scroll")
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(result.skeleton.to_ascii()).monospace(),
                            )
                            .extend(),
                        );
                    });
            });
    }
}

/// Renders one button per `PreprocessingExample` and returns the clicked one.
fn example_buttons(ui: &mut egui::Ui) -> Option<PreprocessingExample> {
    let mut clicked = None;
    for example in PreprocessingExample::ALL {
        if ui.button(example.label()).clicked() {
            clicked = Some(example);
        }
    }
    clicked
}

/// Polish one-line description of what a filter kind does to a terrain mask.
const fn filter_effect_hint(kind: MaskFilterKind) -> &'static str {
    match kind {
        MaskFilterKind::Median => {
            "Usuwa pojedyncze komórki szumu i wypełnia pojedyncze dziury; zaokrągla narożniki."
        }
        MaskFilterKind::Opening => {
            "Usuwa elementy węższe niż okno: szum, ostrogi i cienkie połączenia."
        }
        MaskFilterKind::Closing => {
            "Wypełnia luki węższe niż okno: dziury, szczeliny i wąskie przejścia."
        }
    }
}

fn render_preprocessing_controls(ui: &mut egui::Ui, form: &mut PreprocessingForm) {
    ui.heading("Preprocessing maski");
    ui.checkbox(&mut form.enabled, "Włącz filtrację przed Thinning");
    ui.add_enabled_ui(form.enabled, |ui| {
        egui::ComboBox::from_label("Filtr")
            .selected_text(mask_filter_kind_label(form.kind))
            .show_ui(ui, |ui| {
                for kind in MaskFilterKind::ALL {
                    ui.selectable_value(&mut form.kind, kind, mask_filter_kind_label(kind));
                }
            });
        ui.add(
            egui::Slider::new(&mut form.radius, MIN_FILTER_RADIUS..=MAX_FILTER_RADIUS)
                .text("Promień r"),
        );
        let size = 2 * form.radius + 1;
        ui.weak(format!(
            "Okno {size}×{size}. {}",
            filter_effect_hint(form.kind)
        ));
    });
}

fn render_preprocessing_comparison(
    ui: &mut egui::Ui,
    comparison: &PreprocessingComparison,
    steps: &[MaskFilter],
) {
    egui::Grid::new("preprocessing_comparison_grid")
        .num_columns(2)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            ui.label("Preprocessing:");
            ui.strong(describe_preprocessing(steps));
            ui.end_row();

            ui.label("Komórki 1 przed / po:");
            ui.label(format!(
                "{} / {}",
                comparison.before.foreground_count(),
                comparison.after.foreground_count()
            ));
            ui.end_row();

            ui.label("Usunięte (1 → 0):");
            ui.colored_label(
                egui::Color32::from_rgb(230, 90, 90),
                comparison.removed_cells.to_string(),
            );
            ui.end_row();

            ui.label("Dodane (0 → 1):");
            ui.colored_label(
                egui::Color32::from_rgb(90, 200, 120),
                comparison.added_cells.to_string(),
            );
            ui.end_row();

            ui.label("Składowe 8-spójne:");
            ui.label(format!(
                "{} → {}",
                comparison.components_before, comparison.components_after
            ));
            ui.end_row();

            ui.label("Zamknięte dziury tła:");
            ui.label(format!(
                "{} → {}",
                comparison.holes_before, comparison.holes_after
            ));
            ui.end_row();
        });

    if steps.is_empty() {
        ui.weak("Filtracja wyłączona – maska trafia do Thinning bez zmian.");
    } else if !comparison.preserves_topology() {
        ui.colored_label(
            egui::Color32::from_rgb(230, 175, 70),
            "Filtr zmienił liczbę składowych lub dziur – mógł usunąć znaczącą strukturę \
             (np. przerwać cienkie połączenie albo zamknąć przejście).",
        );
    } else if comparison.is_unchanged() {
        ui.weak("Filtr nie zmienił maski.");
    }

    if !steps.is_empty() && comparison.before.values().len() <= MAX_FULL_TEXT_PREVIEW_CELLS {
        ui.add_space(4.0);
        ui.label("Różnice (# bez zmian 1, . bez zmian 0, - usunięta, + dodana):");
        egui::ScrollArea::horizontal()
            .id_salt("preprocessing_diff_scroll")
            .show(ui, |ui| {
                ui.add(
                    egui::Label::new(egui::RichText::new(comparison.to_diff_ascii()).monospace())
                        .extend(),
                );
            });
    }
}

fn render_binary_mask_details(ui: &mut egui::Ui, mask: &BinaryMask, polarity: MaskPolarity) {
    let transform = mask.transform();
    let total = mask.values().len();
    let ones = mask.foreground_count();
    let zeros = total.saturating_sub(ones);
    let polarity_label = match polarity {
        MaskPolarity::Terrain => "Teren (1 = teren)",
        MaskPolarity::FreeSpace => "Wolna przestrzeń (1 = wolna)",
    };

    egui::Grid::new("binary_mask_stats_grid")
        .num_columns(2)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            ui.label("Wymiary:");
            ui.strong(format!("{} × {}", mask.width(), mask.height()));
            ui.end_row();

            ui.label("Przesunięcie (offset):");
            ui.strong(format!(
                "({}, {})",
                transform.offset_x(),
                transform.offset_y()
            ));
            ui.end_row();

            ui.label("Skala:");
            ui.label(transform.scale().to_string());
            ui.end_row();

            ui.label("Polaryzacja:");
            ui.label(polarity_label);
            ui.end_row();

            ui.label("Komórki 1 / 0:");
            ui.label(format!("{ones} / {zeros}"));
            ui.end_row();
        });

    ui.separator();
    ui.label("Macierz wartości 0/1:");

    if total <= MAX_FULL_TEXT_PREVIEW_CELLS {
        let matrix = format_mask_zero_one_matrix(mask);
        egui::ScrollArea::horizontal()
            .id_salt("binary_mask_01_scroll")
            .show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(matrix).monospace()).extend());
            });
    } else {
        let preview_w = mask.width().min(32);
        let preview_h = mask.height().min(32);
        ui.weak(format!(
            "Maska {} × {} przekracza {} komórek – pokazano fragment 0/1 ({} × {}):",
            mask.width(),
            mask.height(),
            MAX_FULL_TEXT_PREVIEW_CELLS,
            preview_w,
            preview_h
        ));

        let mut snippet = String::new();
        for y in 0..preview_h {
            if y > 0 {
                snippet.push('\n');
            }
            for x in 0..preview_w {
                if x > 0 {
                    snippet.push(' ');
                }
                let bit = mask.get(x, y).unwrap_or(0);
                snippet.push(if bit == 1 { '1' } else { '0' });
            }
        }
        egui::ScrollArea::horizontal()
            .id_salt("binary_mask_01_snippet_scroll")
            .show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(snippet).monospace()).extend());
            });
    }
}

/// Cell pointed at on the map canvas; `stroke_start` marks a click or the first frame of a
/// drag.
#[derive(Debug, Clone, Copy)]
struct CanvasEdit {
    x: i64,
    y: i64,
    stroke_start: bool,
}

/// Renders the Active Tool choice grouped by element kind; returns a newly selected `Tool`.
fn render_tool_palette(ui: &mut egui::Ui, active_tool: Tool) -> Option<Tool> {
    let mut requested = None;
    ui.label(format!("Aktywne narzędzie: {}", tool_label(active_tool)));
    ui.label("Pędzel terenu (katalog terenu):");
    ui.horizontal_wrapped(|ui| {
        for terrain_type in TerrainType::ALL {
            let tool = Tool::TerrainBrush(terrain_type);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                let (swatch, _) =
                    ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                ui.painter()
                    .rect_filled(swatch, 2.0, terrain_color(Some(terrain_type)));
                if ui
                    .selectable_label(active_tool == tool, terrain_type_label(terrain_type))
                    .clicked()
                {
                    requested = Some(tool);
                }
            });
        }
    });
    ui.label("Pędzel obiektów:");
    ui.horizontal_wrapped(|ui| {
        for object_type in ObjectType::ALL {
            let tool = Tool::ObjectBrush(object_type);
            if ui
                .selectable_label(active_tool == tool, object_type_label(object_type))
                .clicked()
            {
                requested = Some(tool);
            }
        }
    });
    if ui
        .selectable_label(active_tool == Tool::Eraser, "Gumka")
        .clicked()
    {
        requested = Some(Tool::Eraser);
    }
    ui.label("Wypełnianie (Flood Fill):");
    ui.horizontal_wrapped(|ui| {
        for terrain_type in TerrainType::ALL {
            let tool = Tool::FloodFill(terrain_type);
            if ui
                .selectable_label(active_tool == tool, terrain_type_label(terrain_type))
                .clicked()
            {
                requested = Some(tool);
            }
        }
    });
    requested
}

/// Whether `tool` places or removes elements on a `Layer` of `kind`.
const fn tool_fits_layer(tool: Tool, kind: LayerKind) -> bool {
    match tool {
        Tool::TerrainBrush(_) | Tool::FloodFill(_) => matches!(kind, LayerKind::Terrain),
        Tool::ObjectBrush(_) => matches!(kind, LayerKind::GameplayObject),
        Tool::Eraser => true,
    }
}

/// Fill colour of a `TerrainElement`; identifiers outside the catalogue use a neutral green.
const fn terrain_color(terrain_type: Option<TerrainType>) -> egui::Color32 {
    match terrain_type {
        Some(TerrainType::Rock) => egui::Color32::from_rgb(130, 130, 140),
        Some(TerrainType::Soil) => egui::Color32::from_rgb(140, 100, 60),
        Some(TerrainType::Sand) => egui::Color32::from_rgb(225, 200, 120),
        Some(TerrainType::Ice) => egui::Color32::from_rgb(150, 210, 240),
        None => egui::Color32::from_rgb(95, 130, 85),
    }
}

/// Marker colour of a `GameplayObject`.
const fn object_color(object_type: ObjectType) -> egui::Color32 {
    match object_type {
        ObjectType::Start => egui::Color32::from_rgb(60, 200, 90),
        ObjectType::Exit => egui::Color32::from_rgb(220, 70, 70),
        ObjectType::Key => egui::Color32::from_rgb(230, 200, 50),
        ObjectType::Enemy => egui::Color32::from_rgb(170, 90, 220),
    }
}

/// Draws the `LevelMap` with overlays and returns the cell under a click or drag, in signed
/// document coordinates (it may lie outside `Dimensions` when dragging past the edge).
fn render_level_map_grid(
    ui: &mut egui::Ui,
    map: &LevelMap,
    active_selection: Option<Selection>,
    analysis: Option<&AnalysisResult>,
    preprocessing: Option<&PreprocessingComparison>,
    overlays: OverlayVisibility,
) -> Option<CanvasEdit> {
    let dims = map.dimensions();
    let width_f = dims.width() as f32;
    let height_f = dims.height() as f32;

    let available = (ui.available_size() - egui::vec2(24.0, 32.0)).max(egui::vec2(64.0, 64.0));
    let fit_cell = (available.x / width_f).min(available.y / height_f);
    let max_canvas_cell = (2048.0 / width_f.max(height_f)).min(36.0);
    let cell_px = fit_cell.clamp(max_canvas_cell.min(12.0), 36.0);

    let grid_pixel_size = egui::vec2(width_f * cell_px, height_f * cell_px);

    egui::ScrollArea::both()
        .id_salt("level_map_canvas_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let (response, painter) =
                ui.allocate_painter(grid_pixel_size, egui::Sense::click_and_drag());
            let rect = response.rect;

            // Grid background
            painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(30, 34, 40));

            // Draw occupied cells on visible layers when cell size allows distinct blocks;
            // gameplay objects are drawn as discs over the terrain.
            if cell_px >= 2.0 {
                for layer in map.layers() {
                    if !layer.is_visible() {
                        continue;
                    }
                    for (x, y, element) in layer.elements() {
                        let cell_rect = egui::Rect::from_min_size(
                            rect.min + egui::vec2(x as f32 * cell_px, y as f32 * cell_px),
                            egui::vec2(cell_px, cell_px),
                        );
                        match element {
                            PlacedElement::Terrain(terrain) => {
                                painter.rect_filled(
                                    cell_rect,
                                    0.0,
                                    terrain_color(terrain.terrain_type()),
                                );
                                if overlays.show_terrain_connections {
                                    terrain_variants::draw(&painter, cell_rect, layer, x, y);
                                }
                            }
                            PlacedElement::GameplayObject(object) => {
                                painter.circle_filled(
                                    cell_rect.center(),
                                    cell_px * 0.35,
                                    object_color(object.object_type),
                                );
                            }
                        }
                    }
                }
            }

            // Cells removed or added by Preprocessing, mapped into document coordinates
            if let Some(comparison) = preprocessing
                && overlays.show_preprocessing_changes
                && cell_px >= 3.0
            {
                let transform = comparison.before.transform();
                let inset = (cell_px * 0.12).min(2.0);
                for (mx, my, change) in comparison.changed_cells() {
                    let (doc_x, doc_y) = transform.to_document_coords(mx, my);
                    let cell_rect = egui::Rect::from_min_size(
                        rect.min
                            + egui::vec2(
                                (doc_x as f32) * cell_px + inset,
                                (doc_y as f32) * cell_px + inset,
                            ),
                        egui::vec2(cell_px - 2.0 * inset, cell_px - 2.0 * inset),
                    );
                    match change {
                        CellChange::Removed => {
                            let stroke =
                                egui::Stroke::new(2.0, egui::Color32::from_rgb(235, 80, 80));
                            painter.line_segment(
                                [cell_rect.left_top(), cell_rect.right_bottom()],
                                stroke,
                            );
                            painter.line_segment(
                                [cell_rect.right_top(), cell_rect.left_bottom()],
                                stroke,
                            );
                        }
                        CellChange::Added => {
                            painter.rect_filled(
                                cell_rect,
                                0.0,
                                egui::Color32::from_rgba_unmultiplied(90, 210, 120, 90),
                            );
                        }
                    }
                    painter.rect_stroke(
                        cell_rect,
                        0.0,
                        egui::Stroke::new(
                            1.5,
                            match change {
                                CellChange::Removed => egui::Color32::from_rgb(235, 80, 80),
                                CellChange::Added => egui::Color32::from_rgb(90, 210, 120),
                            },
                        ),
                        egui::StrokeKind::Inside,
                    );
                }
            }

            // Skeleton & FeaturePoint overlays mapped into document coordinates
            if let Some(res) = analysis
                && cell_px >= 3.0
            {
                if overlays.show_skeleton {
                    let skel_w = res.skeleton.width() as usize;
                    let inset = (cell_px * 0.25).min(4.0);
                    for (idx, &val) in res.skeleton.mask().values().iter().enumerate() {
                        if val == 0 {
                            continue;
                        }
                        let mx = (idx % skel_w) as u32;
                        let my = (idx / skel_w) as u32;
                        let (doc_x, doc_y) = res.transform.to_document_coords(mx, my);
                        let skel_rect = egui::Rect::from_min_size(
                            rect.min
                                + egui::vec2(
                                    (doc_x as f32) * cell_px + inset,
                                    (doc_y as f32) * cell_px + inset,
                                ),
                            egui::vec2(cell_px - 2.0 * inset, cell_px - 2.0 * inset),
                        );
                        painter.rect_filled(
                            skel_rect,
                            2.0,
                            egui::Color32::from_rgba_unmultiplied(110, 225, 255, 210),
                        );
                    }
                }

                if overlays.show_feature_points {
                    let radius = (cell_px * 0.32).clamp(2.5, 8.0);
                    for fp in &res.feature_points {
                        let (doc_x, doc_y) = fp.document_coords(res.transform);
                        let center = rect.min
                            + egui::vec2(
                                ((doc_x as f32) + 0.5) * cell_px,
                                ((doc_y as f32) + 0.5) * cell_px,
                            );
                        let color = match fp.category {
                            FeaturePointCategory::Isolated => egui::Color32::WHITE,
                            FeaturePointCategory::Endpoint => egui::Color32::from_rgb(255, 165, 50),
                            FeaturePointCategory::PathPoint => {
                                egui::Color32::from_rgb(130, 210, 250)
                            }
                            FeaturePointCategory::Bifurcation => {
                                egui::Color32::from_rgb(245, 85, 220)
                            }
                            FeaturePointCategory::Crossing => egui::Color32::from_rgb(245, 70, 70),
                        };
                        painter.circle_filled(center, radius, color);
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

            // Highlighted rectangular Selection region for BinaryMask conversion
            if let Some(sel) = active_selection {
                let sel_rect = egui::Rect::from_min_size(
                    rect.min + egui::vec2((sel.x() as f32) * cell_px, (sel.y() as f32) * cell_px),
                    egui::vec2(
                        (sel.width() as f32) * cell_px,
                        (sel.height() as f32) * cell_px,
                    ),
                );
                painter.rect_filled(
                    sel_rect,
                    0.0,
                    egui::Color32::from_rgba_unmultiplied(70, 175, 240, 28),
                );
                painter.rect_stroke(
                    sel_rect,
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::from_rgb(80, 195, 255)),
                    egui::StrokeKind::Inside,
                );
            }

            // Cell under a click or drag, passed to the Active Tool
            let edited_cell = if response.clicked() || response.dragged() {
                let stroke_start = response.clicked() || response.drag_started();
                response.interact_pointer_pos().map(|pointer| {
                    let rel = pointer - rect.min;
                    CanvasEdit {
                        x: (rel.x / cell_px).floor() as i64,
                        y: (rel.y / cell_px).floor() as i64,
                        stroke_start,
                    }
                })
            } else {
                None
            };

            // Hovered cell coordinate readout
            if let Some(pointer_pos) = response.hover_pos()
                && rect.contains(pointer_pos)
            {
                let rel = pointer_pos - rect.min;
                let cx = ((rel.x / cell_px).floor() as u32).min(dims.width() - 1);
                let cy = ((rel.y / cell_px).floor() as u32).min(dims.height() - 1);
                let mut tooltip = format!("Komórka ({cx}, {cy})");
                if overlays.show_variant_details
                    && let Some(details) = piwo_app::terrain_variant_details(map, cx, cy)
                {
                    tooltip.push('\n');
                    tooltip.push_str(&details);
                }
                response.on_hover_text(tooltip);
            }

            edited_cell
        })
        .inner
}

#[cfg(test)]
mod tests {
    use piwo_app::TerrainElement;

    use super::*;

    #[test]
    fn terrain_catalogue_types_have_distinct_colours() {
        let colours: std::collections::BTreeSet<_> = TerrainType::ALL
            .into_iter()
            .map(|terrain_type| terrain_color(Some(terrain_type)).to_array())
            .collect();
        assert_eq!(colours.len(), TerrainType::ALL.len());
        assert!(!colours.contains(&terrain_color(None).to_array()));
    }

    #[test]
    fn clicks_apply_active_tool_and_report_invalid_edits() {
        let mut app = PiwoApp::new();
        app.session.create_new_map(6, 4).unwrap();

        app.session
            .set_active_tool(Tool::TerrainBrush(TerrainType::Soil));
        app.apply_tool_at(2, 1);
        let map = app.session.current_map().unwrap();
        assert_eq!(map.version(), 1);
        assert!(map.is_terrain_occupied(2, 1));
        assert!(app.status_message.is_none());

        app.apply_tool_at(-1, 1);
        assert_eq!(app.session.current_map().unwrap().version(), 1);
        assert!(
            app.status_message
                .as_deref()
                .is_some_and(|msg| msg.contains("poza wymiarami"))
        );

        app.session
            .set_active_tool(Tool::ObjectBrush(ObjectType::Start));
        app.apply_tool_at(0, 0);
        assert!(
            app.status_message
                .as_deref()
                .is_some_and(|msg| msg.contains("terenu"))
        );
        assert!(!tool_fits_layer(
            app.session.active_tool(),
            app.session.current_map().unwrap().active_layer().kind()
        ));
    }

    #[test]
    fn saves_and_opens_map_file_from_gui_controller() {
        let path =
            std::env::temp_dir().join(format!("piwo-gui-save-open-{}.json", std::process::id()));
        let mut app = PiwoApp::new();
        app.session.create_new_map(5, 3).unwrap();
        app.apply_tool_at(1, 1);
        app.save_map_to(&path);
        assert!(
            app.status_message
                .as_deref()
                .is_some_and(|msg| msg.starts_with("Zapisano mapę"))
        );

        let mut reopened = PiwoApp::new();
        reopened.open_map_from(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(
            reopened.session.current_map(),
            app.session.current_map(),
            "{:?}",
            reopened.status_message
        );
        assert!(
            reopened
                .status_message
                .as_deref()
                .is_some_and(|msg| msg.starts_with("Wczytano"))
        );
    }

    #[test]
    fn library_lists_saved_map_and_records_only_successful_opens() {
        let dir = std::env::temp_dir().join(format!("piwo-gui-library-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let index = dir.join("map_library.json");
        let map_file = dir.join("arena.json");
        std::fs::create_dir_all(&dir).unwrap();

        let mut app = PiwoApp::new();
        app.load_library(&index);
        app.session.create_new_map_named("Arena", 5, 3).unwrap();
        app.save_map_to(&map_file);
        let entry = app
            .library
            .as_ref()
            .unwrap()
            .entry(&map_file)
            .unwrap()
            .clone();
        assert_eq!(entry.name, "Arena");
        assert_eq!(entry.last_opened, None);

        app.handle_library_action(map_library_window::LibraryAction::Open(map_file.clone()));
        let opened = app
            .library
            .as_ref()
            .unwrap()
            .entry(&map_file)
            .unwrap()
            .last_opened;
        assert!(opened.is_some(), "{:?}", app.status_message);

        std::fs::write(&map_file, "{ broken").unwrap();
        app.handle_library_action(map_library_window::LibraryAction::Open(map_file.clone()));
        let after_failure = app
            .library
            .as_ref()
            .unwrap()
            .entry(&map_file)
            .unwrap()
            .last_opened;
        assert_eq!(after_failure, opened);

        let mut restarted = PiwoApp::new();
        restarted.load_library(&index);
        let persisted = restarted
            .library
            .as_ref()
            .unwrap()
            .entry(&map_file)
            .unwrap()
            .last_opened;
        assert_eq!(persisted, opened);

        restarted
            .handle_library_action(map_library_window::LibraryAction::Remove(map_file.clone()));
        assert!(restarted.library.as_ref().unwrap().entries().is_empty());
        assert!(map_file.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_open_keeps_document_and_says_so() {
        let mut app = PiwoApp::new();
        app.session.create_new_map(4, 4).unwrap();
        app.apply_tool_at(0, 0);
        let before = app.session.current_map().unwrap().clone();

        app.open_map_from(&std::env::temp_dir().join("piwo-gui-brak-pliku.json"));
        assert_eq!(app.session.current_map(), Some(&before));
        assert!(
            app.status_message
                .as_deref()
                .is_some_and(|msg| msg.ends_with("Bieżący dokument nie został zmieniony."))
        );
    }

    #[test]
    fn default_file_name_replaces_characters_not_allowed_in_file_names() {
        assert_eq!(default_map_file_name("Jaskinia 1"), "Jaskinia 1.json");
        assert_eq!(default_map_file_name("a/b:c?"), "a_b_c_.json");
        assert_eq!(default_map_file_name("  "), "mapa.json");
    }

    #[test]
    fn import_panel_previews_mask_and_creates_structure() {
        let mut panel = ImportPanel::default();
        // Dark 2x2 block in the top-left corner of a light 4x4 image.
        let pixels: Vec<u8> = (0..16)
            .flat_map(|i| {
                let v = if i % 4 < 2 && i / 4 < 2 { 0 } else { 255 };
                [v, v, v]
            })
            .collect();
        panel.set_image(None, RgbImage::new(4, 4, pixels).unwrap());
        assert_eq!(panel.selection.width, 4);

        panel.refresh_preview(&egui::Context::default());
        let (mask, _) = panel.preview.as_ref().unwrap();
        assert_eq!(mask.foreground_count(), 4);

        panel.scale = 2;
        panel.create_structure();
        assert_eq!(panel.structure.as_ref().unwrap().elements().len(), 1);
        assert!(matches!(panel.feedback, Some(ImportFeedback::Info(_))));

        panel.anchor = (9, 0);
        panel.create_structure();
        assert!(panel.structure.is_none());
        assert!(matches!(panel.feedback, Some(ImportFeedback::Error(_))));
    }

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

    #[test]
    fn selection_form_applies_subregion_and_preserves_previous_on_invalid_bounds() {
        let mut app = PiwoApp::new();
        app.session.create_new_map(10, 8).unwrap();

        app.selection_form.use_subregion = true;
        app.selection_form.x_input = "2".to_owned();
        app.selection_form.y_input = "3".to_owned();
        app.selection_form.width_input = "4".to_owned();
        app.selection_form.height_input = "5".to_owned();
        app.apply_selection_form();

        assert!(app.selection_form.error_message.is_none());
        let mask = app.session.current_binary_mask().unwrap();
        assert_eq!(mask.width(), 4);
        assert_eq!(mask.height(), 5);
        assert_eq!(mask.transform().offset_x(), 2);
        assert_eq!(mask.transform().offset_y(), 3);

        app.selection_form.width_input = "99".to_owned();
        app.apply_selection_form();
        assert!(app.selection_form.error_message.is_some());
        let preserved = app.session.current_binary_mask().unwrap();
        assert_eq!(preserved.width(), 4);
        assert_eq!(preserved.transform().offset_x(), 2);
    }

    #[test]
    fn preprocessing_form_filters_example_and_marks_analysis_stale() {
        let mut app = PiwoApp::new();
        app.open_preprocessing_example(PreprocessingExample::ThinConnection);
        assert_eq!(
            app.session.current_map().unwrap().name(),
            PreprocessingExample::ThinConnection.label()
        );

        app.trigger_current_source_analysis();
        assert!(app.session.is_last_analysis_current());

        app.preprocessing_form = PreprocessingForm {
            enabled: true,
            kind: MaskFilterKind::Opening,
            radius: 1,
        };
        app.session
            .set_preprocessing(app.preprocessing_form.steps());
        app.refresh_preprocessing_comparison();
        assert!(app.preprocessing_error.is_none());
        assert!(!app.session.is_last_analysis_current());

        let comparison = app.session.preprocessing_comparison().unwrap();
        assert_eq!(comparison.components_before, 1);
        assert_eq!(comparison.components_after, 2);

        app.preprocessing_form.enabled = false;
        assert!(app.preprocessing_form.steps().is_empty());
    }

    #[test]
    fn occupied_terrain_analysis_runs_from_gui_controller_and_tracks_freshness() {
        let mut app = PiwoApp::new();
        app.session.create_new_map(9, 5).unwrap();
        for x in 1..=7 {
            for y in 1..=3 {
                app.session
                    .set_cell_on_active_layer(
                        x,
                        y,
                        Some(PlacedElement::Terrain(TerrainElement::new("wall"))),
                    )
                    .unwrap();
            }
        }

        app.trigger_occupied_terrain_analysis();
        assert!(app.session.is_last_analysis_current());
        let res = app.session.last_analysis().unwrap();
        assert_eq!(res.settings.thinning_method, "guo-hall");
        assert_eq!(res.feature_points.len(), 2);

        // Editing the document marks the cached analysis as stale
        app.session.set_cell_on_active_layer(0, 0, None).unwrap();
        assert!(!app.session.is_last_analysis_current());
    }
}
