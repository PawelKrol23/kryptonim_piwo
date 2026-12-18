//! Map Library window (PIWO08): saved maps with name and last successful open time, sorting
//! by both fields and grouping by name or by calendar date of the last open.
use std::path::{Path, PathBuf};

use eframe::egui;
use piwo_app::{
    LibraryGrouping, LibrarySort, LibrarySortKey, MapLibrary, MapLibraryEntry, format_last_opened,
};

/// State of the Map Library window.
#[derive(Debug, Default)]
pub(super) struct LibraryWindow {
    pub open: bool,
    pub sort: LibrarySort,
    pub grouping: LibraryGrouping,
}

/// Action requested from the Map Library window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum LibraryAction {
    /// Open the map stored in this file.
    Open(PathBuf),
    /// Remove this file from the library; the file itself is kept.
    Remove(PathBuf),
}

/// Renders the window when it is open and returns the requested action.
pub(super) fn show(
    ctx: &egui::Context,
    state: &mut LibraryWindow,
    library: Option<&MapLibrary>,
    library_error: Option<&str>,
    current_file: Option<&Path>,
) -> Option<LibraryAction> {
    let mut open = state.open;
    let mut action = None;
    egui::Window::new("Biblioteka map")
        .open(&mut open)
        .default_width(560.0)
        .show(ctx, |ui| {
            if let Some(error) = library_error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            let Some(library) = library else {
                ui.label("Biblioteka map jest niedostępna.");
                return;
            };
            render_controls(ui, state);
            ui.separator();
            if library.entries().is_empty() {
                ui.label("Biblioteka jest pusta. Zapisz mapę, aby ją tu dodać.");
                return;
            }
            egui::ScrollArea::vertical()
                .max_height(420.0)
                .show(ui, |ui| {
                    for group in library.grouped_local(state.grouping, state.sort) {
                        if !group.label.is_empty() {
                            ui.add_space(4.0);
                            ui.strong(format!("{} ({})", group.label, group.entries.len()));
                        }
                        ui.push_id(&group.label, |ui| {
                            action = render_rows(ui, state, &group.entries, current_file)
                                .or(action.take());
                        });
                    }
                });
        });
    state.open = open;
    action
}

fn render_controls(ui: &mut egui::Ui, state: &mut LibraryWindow) {
    ui.horizontal(|ui| {
        ui.label("Grupuj:");
        ui.radio_value(&mut state.grouping, LibraryGrouping::None, "bez grup");
        ui.radio_value(&mut state.grouping, LibraryGrouping::Name, "według nazwy");
        ui.radio_value(
            &mut state.grouping,
            LibraryGrouping::OpenDate,
            "według daty otwarcia",
        );
    });
    ui.label("Kliknij nagłówek kolumny, aby sortować; ponowne kliknięcie odwraca kolejność.");
}

/// Header button of a sortable column; clicking selects the column or flips the order.
fn sort_header(ui: &mut egui::Ui, state: &mut LibraryWindow, key: LibrarySortKey, title: &str) {
    let arrow = match (state.sort.key == key, state.sort.ascending) {
        (true, true) => " ▲",
        (true, false) => " ▼",
        (false, _) => "",
    };
    if ui.button(format!("{title}{arrow}")).clicked() {
        state.sort = if state.sort.key == key {
            LibrarySort {
                key,
                ascending: !state.sort.ascending,
            }
        } else {
            LibrarySort {
                key,
                // Newest first is the useful default for open times.
                ascending: key == LibrarySortKey::Name,
            }
        };
    }
}

fn render_rows(
    ui: &mut egui::Ui,
    state: &mut LibraryWindow,
    entries: &[&MapLibraryEntry],
    current_file: Option<&Path>,
) -> Option<LibraryAction> {
    let mut action = None;
    egui::Grid::new("library_rows")
        .num_columns(4)
        .striped(true)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            sort_header(ui, state, LibrarySortKey::Name, "Nazwa");
            sort_header(ui, state, LibrarySortKey::LastOpened, "Ostatnie otwarcie");
            ui.label("Plik");
            ui.label("");
            ui.end_row();
            for entry in entries {
                let is_current = current_file == Some(entry.path.as_path());
                let name = if is_current {
                    format!("{} (bieżący dokument)", entry.name)
                } else {
                    entry.name.clone()
                };
                ui.label(name);
                ui.label(format_last_opened(entry.last_opened));
                let file = entry.path.file_name().map_or_else(
                    || entry.path.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                );
                ui.label(file)
                    .on_hover_text(entry.path.display().to_string());
                ui.horizontal(|ui| {
                    if ui.button("Otwórz").clicked() {
                        action = Some(LibraryAction::Open(entry.path.clone()));
                    }
                    if ui
                        .small_button("Usuń z biblioteki")
                        .on_hover_text("Usuwa wpis z biblioteki; plik mapy zostaje na dysku.")
                        .clicked()
                    {
                        action = Some(LibraryAction::Remove(entry.path.clone()));
                    }
                });
                ui.end_row();
            }
        });
    action
}
