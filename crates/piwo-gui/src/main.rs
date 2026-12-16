//! GUI binary (`eframe`/`egui`). Delegates all logic to `piwo-app` and renders state.

#![forbid(unsafe_code)]

use eframe::egui;

fn main() -> anyhow::Result<()> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "PIWO Level Map",
        native_options,
        Box::new(|_cc| Ok(Box::new(PiwoApp::default()))),
    )
    .map_err(|err| anyhow::anyhow!("nie udało się uruchomić okna: {err}"))
}

#[derive(Default)]
struct PiwoApp {}

impl eframe::App for PiwoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("PIWO Level Map");
        });
    }
}
