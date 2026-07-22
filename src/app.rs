//! `app` — the top-level eframe application (see `docs/architecture.md`: `app`
//! owns the window and event loop). It opens the PDF via `ffi`, hands it to the
//! [`Viewer`](crate::viewer::Viewer), and hosts a thin status bar plus the
//! scrollable page area. No form-fill or JavaScript path is touched — Phase 1
//! is a read-only render.

use eframe::egui;

use crate::ffi::Document;
use crate::viewer::Viewer;

/// The running application. Holds either a ready viewer or a user-visible error
/// explaining why the document could not be opened — never a panic.
pub struct App {
    path: String,
    state: Result<Viewer, String>,
}

impl App {
    /// Opens `path` and prepares the viewer, capturing any failure as a message
    /// to render rather than propagating a panic into the event loop.
    pub fn new(path: String) -> Self {
        let state = Document::open(&path)
            .map(Viewer::new)
            .map_err(|err| format!("Could not open {path}: {err}"));
        Self { path, state }
    }

    fn status_text(&self) -> String {
        match &self.state {
            Ok(viewer) => format!("{}  —  {} pages", self.path, viewer.page_count()),
            Err(_) => format!("{}  —  failed to load", self.path),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let status = self.status_text();
        egui::TopBottomPanel::top("status_bar").show(ctx, |ui| {
            ui.label(status);
        });
        egui::CentralPanel::default().show(ctx, |ui| match &mut self.state {
            Ok(viewer) => viewer.ui(ui),
            Err(message) => {
                ui.colored_label(egui::Color32::RED, message.as_str());
            }
        });
    }
}

/// Launches the native window for the PDF at `path`, blocking until it closes.
pub fn run(path: String) -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "acrojs-viewer",
        options,
        Box::new(|_cc| Ok(Box::new(App::new(path)))),
    )
}
