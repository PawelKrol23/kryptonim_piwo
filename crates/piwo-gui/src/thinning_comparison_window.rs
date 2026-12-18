//! Window comparing the two Thinning methods on the current Binary Mask (PIWO15).
use std::sync::atomic::AtomicBool;

use eframe::egui;
use piwo_app::{
    BinaryMask, ThinningComparison, compare_thinning_methods, thinning_method_label,
    thinning_method_source,
};

use super::PiwoApp;

/// Timed repetitions per method in the editor; the median is shown.
const EDITOR_REPETITIONS: u32 = 5;

/// State of the Thinning comparison window.
#[derive(Debug, Default)]
pub(super) struct ThinningComparisonWindow {
    pub open: bool,
    /// Compared mask, its comparison and the map version it was computed for.
    result: Option<(u64, BinaryMask, ThinningComparison)>,
    error: Option<String>,
}

impl PiwoApp {
    /// Runs both methods on the current Binary Mask (before Preprocessing) and opens the
    /// window with the outcome.
    pub(super) fn run_thinning_comparison(&mut self) {
        let window = &mut self.thinning_comparison;
        window.open = true;
        let Some(version) = self.session.current_map().map(piwo_app::LevelMap::version) else {
            return;
        };
        let outcome = self.session.current_binary_mask().and_then(|mask| {
            compare_thinning_methods(&mask, EDITOR_REPETITIONS, &AtomicBool::new(false))
                .map(|comparison| (version, mask, comparison))
        });
        match outcome {
            Ok(result) => {
                window.result = Some(result);
                window.error = None;
            }
            Err(err) => {
                window.result = None;
                window.error = Some(err.to_string());
            }
        }
    }

    /// Renders the window; a click on „Porównaj ponownie” reruns the comparison.
    pub(super) fn render_thinning_comparison_window(&mut self, ctx: &egui::Context) {
        let current_version = self.session.current_map().map(piwo_app::LevelMap::version);
        let window = &mut self.thinning_comparison;
        let mut open = window.open;
        let mut rerun = false;
        egui::Window::new("Porównanie metod Thinning")
            .open(&mut open)
            .default_width(620.0)
            .show(ctx, |ui| {
                if let Some(error) = &window.error {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
                if let Some((version, mask, comparison)) = &window.result {
                    if Some(*version) != current_version {
                        ui.colored_label(
                            ui.visuals().warn_fg_color,
                            "Mapa zmieniła się po porównaniu – wynik jest nieaktualny.",
                        );
                    }
                    render_comparison(ui, mask, comparison);
                }
                ui.separator();
                rerun = ui.button("Porównaj ponownie").clicked();
            });
        window.open = open;
        if rerun {
            self.run_thinning_comparison();
        }
    }
}

fn render_comparison(ui: &mut egui::Ui, mask: &BinaryMask, comparison: &ThinningComparison) {
    ui.label(format!(
        "Wejście (to samo dla obu metod): Binary Mask {} × {}, pikseli 1: {}, składowe 8-spójne: {}, dziury: {}",
        comparison.width,
        comparison.height,
        comparison.input_pixels,
        comparison.input_components,
        comparison.input_holes
    ));
    egui::Grid::new("thinning_comparison_table")
        .striped(true)
        .num_columns(6)
        .show(ui, |ui| {
            for header in [
                "Metoda",
                "Piksele",
                "Składowe / dziury",
                "Topologia",
                "Końce / rozw. / skrzyż.",
                "Czas (mediana)",
            ] {
                ui.strong(header);
            }
            ui.end_row();
            for run in &comparison.runs {
                ui.label(thinning_method_label(run.method))
                    .on_hover_text(thinning_method_source(run.method));
                ui.label(run.skeleton.pixel_count().to_string());
                ui.label(format!("{} / {}", run.components, run.holes));
                if run.preserves_topology(comparison) {
                    ui.label("zachowana");
                } else {
                    ui.colored_label(ui.visuals().error_fg_color, "zmieniona");
                }
                let [_, endpoints, bifurcations, crossings] = run.categories;
                ui.label(format!("{endpoints} / {bifurcations} / {crossings}"));
                ui.label(format!("{:.3} ms", run.median_time.as_secs_f64() * 1000.0));
                ui.end_row();
            }
        });
    ui.label(format!(
        "Różniące się komórki szkieletów: {} (czas: mediana z {} uruchomień, build debug w edytorze – pomiary porównawcze w docs/algorithms/porownanie-thinning.md)",
        comparison.differing_cells, comparison.repetitions
    ));
    ui.horizontal_top(|ui| {
        for run in &comparison.runs {
            ui.vertical(|ui| {
                ui.strong(thinning_method_label(run.method));
                draw_skeleton(ui, mask, run.skeleton.mask());
            });
        }
    });
    ui.weak("Szary: wejściowa maska, kolor: szkielet.");
}

/// Draws the input mask in grey with the skeleton on top, scaled to at most 280 px.
fn draw_skeleton(ui: &mut egui::Ui, input: &BinaryMask, skeleton: &BinaryMask) {
    let (w, h) = (input.width(), input.height());
    let cell = (280.0 / w.max(h) as f32).clamp(1.0, 14.0);
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(cell * w as f32, cell * h as f32),
        egui::Sense::hover(),
    );
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(30, 33, 38));
    for y in 0..h {
        for x in 0..w {
            let colour = if skeleton.get(x, y) == Ok(1) {
                egui::Color32::from_rgb(255, 170, 40)
            } else if input.get(x, y) == Ok(1) {
                egui::Color32::from_rgb(95, 100, 110)
            } else {
                continue;
            };
            let min = rect.min + egui::vec2(x as f32 * cell, y as f32 * cell);
            painter.rect_filled(
                egui::Rect::from_min_size(min, egui::vec2(cell, cell)),
                0.0,
                colour,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::PiwoApp;

    #[test]
    fn comparison_runs_both_methods_on_the_current_mask() {
        let mut app = PiwoApp::new();
        app.session.create_new_map(8, 5).unwrap();
        for x in 1..7 {
            for y in 1..4 {
                app.apply_tool_at(x, y);
            }
        }
        app.run_thinning_comparison();
        let (_, mask, comparison) = app.thinning_comparison.result.as_ref().unwrap();
        assert_eq!(comparison.input_pixels, mask.foreground_count());
        assert_eq!(comparison.input_pixels, 18);
        assert_eq!(comparison.runs.len(), 2);
        assert!(app.thinning_comparison.open);
        assert!(app.thinning_comparison.error.is_none());
    }
}
