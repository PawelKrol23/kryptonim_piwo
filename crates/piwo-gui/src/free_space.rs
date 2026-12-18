//! Free-space shortcut and background result handling (PIWO02).
use super::{PiwoApp, egui};

impl PiwoApp {
    pub(super) fn start_free_space(&mut self, ctx: egui::Context) {
        match self
            .session
            .start_free_space_analysis(move || ctx.request_repaint())
        {
            Ok(job) => {
                self.free_space = Some(job);
                self.status_message = Some("Analizowanie wolnej przestrzeni…".into());
            }
            Err(message) => self.status_message = Some(message),
        }
    }

    pub(super) fn poll_free_space(&mut self) {
        let Some(job) = &self.free_space else {
            return;
        };
        if job.is_cancelled() {
            self.free_space = None;
            return;
        }
        let Some(outcome) = self.session.poll_free_space_analysis(job) else {
            return;
        };
        self.free_space = None;
        self.status_message = Some(match outcome {
            Ok(()) => {
                self.show_analysis_panel = true;
                "Zakończono analizę wolnej przestrzeni.".into()
            }
            Err(message) => message,
        });
    }
}
