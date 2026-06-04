//! Doctor Dreamer's Mark Down Reader — native entry point.
//!
//! Bare bones by design (Rams #10, "as little design as possible"):
//! open, close, minimize, maximize, full screen, scroll, next/previous page.
//! Nothing else.

#[cfg(target_os = "macos")]
mod menu;

mod app;

use app::DocDreamerApp;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Doctor Dreamer's Mark Down Reader")
            .with_app_id("docdreamer")
            .with_inner_size([820.0, 1040.0])
            .with_min_inner_size([360.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Doctor Dreamer's Mark Down Reader",
        native_options,
        // eframe >= 0.28: the app-creator closure returns a Result.
        Box::new(|cc| Ok(Box::new(DocDreamerApp::new(cc)))),
    )
}
