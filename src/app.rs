//! The eframe application — window chrome + the nine bare-bones controls.
//!
//! Window controls (open/close/minimize/maximize/full screen) are native OS
//! title-bar affordances; this module only wires the keyboard shortcuts and the
//! Markdown rendering. Scroll is an egui `ScrollArea`; paging flips the
//! [`Paginator`] index.

use eframe::egui;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

use docdreamer::document::Document;
use docdreamer::links;
use docdreamer::pagination::{body_after_frontmatter, Paginator, DEFAULT_LINES_PER_PAGE};

const LAST_PATH_KEY: &str = "last_path";

const WELCOME: &str = "# Doctor Dreamer's Mark Down Reader

A bare-bones, lightweight Markdown reader.

## Controls

| Key / Gesture | Action |
|---|---|
| `Cmd-O` or drag & drop | open a file |
| View menu | toggle Continuous / Paged view |
| `Right` / `Page Down` | next page (Paged mode) |
| `Left` / `Page Up` | previous page (Paged mode) |
| `Up` | first page (Paged mode) |
| `Down` | last page (Paged mode) |
| `Cmd-=` / `Cmd--` | zoom in / out |
| `Cmd-0` | reset zoom |
| Pinch trackpad | zoom |
| `F11` | toggle full screen |
| Window buttons | close / minimize / zoom |

To copy text: click and drag to select, then `Cmd-C`.
To copy the whole document source: Edit menu > Copy Source.

---

*Open a `.md` file to begin.*
";

/// Zoom step factor. Each ⌘+ multiplies by this; ⌘- divides.
const ZOOM_STEP: f32 = 1.1;
const ZOOM_MIN: f32 = 0.5;
const ZOOM_MAX: f32 = 4.0;

/// Clamp a proposed zoom factor into the supported range.
fn clamp_zoom(z: f32) -> f32 {
    z.clamp(ZOOM_MIN, ZOOM_MAX)
}

/// Whether to show the whole document in one scroll area or page-by-page.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    #[default]
    Continuous,
    Paged,
}

pub struct DocDreamerApp {
    doc: Document,
    pager: Paginator,
    md_cache: CommonMarkCache,
    fullscreen: bool,
    zoom: f32,
    error: Option<String>,
    view_mode: ViewMode,
    #[cfg(target_os = "macos")]
    mac_menu: crate::menu::MacMenu,
}

impl DocDreamerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Load San Francisco (SFNS) as a Unicode fallback font so that arrows,
        // em-dashes, the Command symbol, and other characters outside Ubuntu-Light's
        // subset render correctly in both the WELCOME screen and user documents.
        // Fails silently if the font file is absent (e.g. unusual macOS layout);
        // egui then falls back to its built-in replacement glyph (a small square).
        #[cfg(target_os = "macos")]
        if let Ok(data) = std::fs::read("/System/Library/Fonts/SFNS.ttf") {
            let mut fonts = egui::FontDefinitions::default();
            fonts
                .font_data
                .insert("SFNS".to_owned(), egui::FontData::from_owned(data).into());
            // Append as last-resort fallback so Ubuntu-Light stays primary.
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .push("SFNS".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push("SFNS".to_owned());
            cc.egui_ctx.set_fonts(fonts);
        }

        #[cfg(target_os = "macos")]
        let mac_menu = crate::menu::build();

        let mut app = Self {
            doc: Document::default(),
            pager: Paginator::new("", DEFAULT_LINES_PER_PAGE),
            md_cache: CommonMarkCache::default(),
            fullscreen: false,
            zoom: 1.0,
            error: None,
            view_mode: ViewMode::Continuous,
            #[cfg(target_os = "macos")]
            mac_menu,
        };

        // Priority: CLI arg > last persisted path > welcome screen.
        if let Some(arg) = std::env::args().nth(1) {
            app.open_path(std::path::PathBuf::from(arg));
        } else if let Some(last) = cc
            .storage
            .and_then(|s| s.get_string(LAST_PATH_KEY))
            .map(std::path::PathBuf::from)
        {
            app.open_path(last);
        } else {
            app.load(Document::from_text(WELCOME));
        }
        app
    }

    fn load(&mut self, doc: Document) {
        self.pager = Paginator::new(&doc.source, DEFAULT_LINES_PER_PAGE);
        self.doc = doc;
        self.error = None;
    }

    fn open_path(&mut self, path: std::path::PathBuf) {
        match Document::from_path(&path) {
            Ok(doc) => self.load(doc),
            Err(e) => self.error = Some(format!("Could not open {}: {e}", path.display())),
        }
    }

    fn open_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Markdown", &["md", "markdown", "mdown", "mkd", "txt"])
            .pick_file()
        {
            self.open_path(path);
        }
    }

    fn set_paged(&mut self, paged: bool) {
        self.view_mode = if paged {
            ViewMode::Paged
        } else {
            ViewMode::Continuous
        };
    }
}

impl eframe::App for DocDreamerApp {
    // Persist the last opened file path so the next launch reopens it.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let Some(path) = &self.doc.path {
            storage.set_string(LAST_PATH_KEY, path.to_string_lossy().into_owned());
        }
    }

    // eframe 0.34 renamed the required trait method from `update` to `ui`.
    // The default `update` wraps `ui` inside a CentralPanel; we receive that
    // panel's `Ui` here and lay out sub-panels with `show_inside`.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Clone the Arc<Context> so we can use it after handing `ui` to panels.
        let ctx = ui.ctx().clone();

        // --- Collect input intents under a read-only borrow first ---
        let mut want_open = false;
        let mut want_next = false;
        let mut want_prev = false;
        let mut want_fullscreen = false;
        let mut want_zoom_in = false;
        let mut want_zoom_out = false;
        let mut want_zoom_reset = false;
        let mut want_first = false;
        let mut want_last = false;
        let mut dropped_path: Option<std::path::PathBuf> = None;
        let mut pinch = 1.0_f32;

        // Read view mode before the closure to avoid capturing &self.
        let paged = self.view_mode == ViewMode::Paged;

        ctx.input(|i| {
            if i.modifiers.command && i.key_pressed(egui::Key::O) {
                want_open = true;
            }
            // ←/→ and PageUp/PageDown step pages — Paged mode only.
            if paged {
                if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::PageDown) {
                    want_next = true;
                }
                if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::PageUp) {
                    want_prev = true;
                }
                // ↑ → first page, ↓ → last page (Paged only; in Continuous they scroll).
                if i.key_pressed(egui::Key::ArrowUp) {
                    want_first = true;
                }
                if i.key_pressed(egui::Key::ArrowDown) {
                    want_last = true;
                }
            }
            if i.key_pressed(egui::Key::F11) {
                want_fullscreen = true;
            }
            // Zoom: ⌘= (same physical key as ⌘+), ⌘-, ⌘0
            if i.modifiers.command && i.key_pressed(egui::Key::Equals) {
                want_zoom_in = true;
            }
            if i.modifiers.command && i.key_pressed(egui::Key::Minus) {
                want_zoom_out = true;
            }
            if i.modifiers.command && i.key_pressed(egui::Key::Num0) {
                want_zoom_reset = true;
            }
            // Trackpad pinch-to-zoom: winit 0.30 delivers the macOS magnify gesture
            // and egui-winit 0.34 maps it to Event::Zoom → InputState::zoom_delta().
            pinch = i.zoom_delta();
            // Drag-and-drop: take the first dropped file path, if any.
            dropped_path = i.raw.dropped_files.first().and_then(|f| f.path.clone());
        });

        // Poll native menu events (macOS only) — merge into the same intent bools.
        #[cfg(target_os = "macos")]
        while let Ok(ev) = muda::MenuEvent::receiver().try_recv() {
            match ev.id().as_ref() {
                crate::menu::ID_OPEN => want_open = true,
                crate::menu::ID_COPY_SOURCE => ctx.copy_text(self.doc.source.clone()),
                crate::menu::ID_FONT_INC => want_zoom_in = true,
                crate::menu::ID_FONT_DEC => want_zoom_out = true,
                crate::menu::ID_FONT_RESET => want_zoom_reset = true,
                crate::menu::ID_VIEW_CONTINUOUS => self.set_paged(false),
                crate::menu::ID_VIEW_PAGED => self.set_paged(true),
                crate::menu::ID_FIRST_PAGE => want_first = true,
                crate::menu::ID_LAST_PAGE => want_last = true,
                crate::menu::ID_HELP => {
                    self.load(docdreamer::document::Document::from_text(WELCOME))
                }
                _ => {}
            }
        }

        // --- Act on intents ---
        if want_open {
            self.open_dialog();
        }
        if let Some(path) = dropped_path {
            self.open_path(path);
        }
        if want_next {
            self.pager.next();
        }
        if want_prev {
            self.pager.prev();
        }
        if want_first {
            self.pager.first();
        }
        if want_last {
            self.pager.last();
        }
        if want_fullscreen {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }
        if want_zoom_in {
            self.zoom = clamp_zoom(self.zoom * ZOOM_STEP);
            ctx.set_zoom_factor(self.zoom);
        }
        if want_zoom_out {
            self.zoom = clamp_zoom(self.zoom / ZOOM_STEP);
            ctx.set_zoom_factor(self.zoom);
        }
        if want_zoom_reset {
            self.zoom = 1.0;
            ctx.set_zoom_factor(self.zoom);
        }
        // Trackpad pinch: apply if non-trivial.
        if (pinch - 1.0).abs() > f32::EPSILON {
            self.zoom = clamp_zoom(self.zoom * pinch);
            ctx.set_zoom_factor(self.zoom);
        }

        // Sync menu check/enabled state to current view mode (macOS only).
        #[cfg(target_os = "macos")]
        self.mac_menu.sync(self.view_mode == ViewMode::Paged);

        // --- Minimal status line: filename + view position ---
        egui::Panel::top("status").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(self.doc.title());
                ui.separator();
                match self.view_mode {
                    ViewMode::Paged => ui.label(format!(
                        "Page {}/{}",
                        self.pager.current_index() + 1,
                        self.pager.page_count()
                    )),
                    ViewMode::Continuous => ui.label("Continuous"),
                };
            });
        });

        // --- Body: scrollable rendered Markdown ---
        egui::CentralPanel::default().show_inside(ui, |ui| {
            if let Some(err) = &self.error {
                ui.colored_label(egui::Color32::RED, err);
                ui.separator();
            }
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let body_src: std::borrow::Cow<str> = match self.view_mode {
                        ViewMode::Continuous => {
                            std::borrow::Cow::Owned(body_after_frontmatter(&self.doc.source))
                        }
                        ViewMode::Paged => std::borrow::Cow::Borrowed(self.pager.current_page()),
                    };
                    CommonMarkViewer::new().show(ui, &mut self.md_cache, &body_src);
                });
        });

        // BlackMage DD-2026-004: neutralize disallowed link schemes before
        // eframe hands the URL to the OS opener. Only http / https / mailto pass;
        // javascript:, file:, data:, schemeless, etc. are dropped (fail closed).
        let blocked = ctx.output_mut(|o| {
            let mut blocked_url: Option<String> = None;
            o.commands.retain(|cmd| {
                if let egui::OutputCommand::OpenUrl(open) = cmd {
                    if !links::is_allowed(&open.url) {
                        blocked_url = Some(open.url.clone());
                        return false;
                    }
                }
                true
            });
            blocked_url
        });
        if let Some(url) = blocked {
            self.error = Some(format!("Blocked link (scheme not allowed): {url}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_clamps_low() {
        assert_eq!(clamp_zoom(0.1), ZOOM_MIN);
    }
    #[test]
    fn zoom_clamps_high() {
        assert_eq!(clamp_zoom(9.9), ZOOM_MAX);
    }
    #[test]
    fn zoom_passes_mid() {
        assert_eq!(clamp_zoom(1.0), 1.0);
    }
    #[test]
    fn view_mode_default_is_continuous() {
        assert_eq!(ViewMode::default(), ViewMode::Continuous);
    }
}
