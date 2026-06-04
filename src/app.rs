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
use docdreamer::pagination::{Paginator, DEFAULT_LINES_PER_PAGE};

const LAST_PATH_KEY: &str = "last_path";

const WELCOME: &str = "# Doctor Dreamer's Mark Down Reader

A bare-bones, lightweight Markdown reader.

## Controls

- **\u{2318}O** \u{2014} open a file
- **Drag & drop** a `.md` file onto the window
- **\u{2192} / Page Down** \u{2014} next page
- **\u{2190} / Page Up** \u{2014} previous page
- **\u{2318}+** / **\u{2318}-** \u{2014} zoom in / out
- **\u{2318}0** \u{2014} reset zoom
- **F11** \u{2014} toggle full screen
- Scroll within a page as usual
- Use the native window buttons to close, minimize, and zoom

---

*Open a `.md` file to begin.*
";

/// Zoom step factor. Each ⌘+ multiplies by this; ⌘- divides.
const ZOOM_STEP: f32 = 1.1;
const ZOOM_MIN: f32 = 0.5;
const ZOOM_MAX: f32 = 4.0;

pub struct DocDreamerApp {
    doc: Document,
    pager: Paginator,
    md_cache: CommonMarkCache,
    fullscreen: bool,
    zoom: f32,
    error: Option<String>,
}

impl DocDreamerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self {
            doc: Document::default(),
            pager: Paginator::new("", DEFAULT_LINES_PER_PAGE),
            md_cache: CommonMarkCache::default(),
            fullscreen: false,
            zoom: 1.0,
            error: None,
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
        let mut dropped_path: Option<std::path::PathBuf> = None;

        ctx.input(|i| {
            if i.modifiers.command && i.key_pressed(egui::Key::O) {
                want_open = true;
            }
            if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::PageDown) {
                want_next = true;
            }
            if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::PageUp) {
                want_prev = true;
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
            // Drag-and-drop: take the first dropped file path, if any.
            dropped_path = i.raw.dropped_files.first().and_then(|f| f.path.clone());
        });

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
        if want_fullscreen {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }
        if want_zoom_in {
            self.zoom = (self.zoom * ZOOM_STEP).min(ZOOM_MAX);
            ctx.set_zoom_factor(self.zoom);
        }
        if want_zoom_out {
            self.zoom = (self.zoom / ZOOM_STEP).max(ZOOM_MIN);
            ctx.set_zoom_factor(self.zoom);
        }
        if want_zoom_reset {
            self.zoom = 1.0;
            ctx.set_zoom_factor(self.zoom);
        }

        // --- Minimal status line: filename + page position ---
        // egui 0.34: use show_inside(ui) instead of the deprecated show(ctx).
        egui::Panel::top("status").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(self.doc.title());
                ui.separator();
                ui.label(format!(
                    "Page {}/{}",
                    self.pager.current_index() + 1,
                    self.pager.page_count()
                ));
            });
        });

        // --- Body: scrollable rendered Markdown for the current page ---
        egui::CentralPanel::default().show_inside(ui, |ui| {
            if let Some(err) = &self.error {
                ui.colored_label(egui::Color32::RED, err);
                ui.separator();
            }
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    CommonMarkViewer::new().show(ui, &mut self.md_cache, self.pager.current_page());
                });
        });

        // BlackMage DD-2026-004: neutralize disallowed link schemes before
        // eframe hands the URL to the OS opener. Only http / https / mailto pass;
        // javascript:, file:, data:, schemeless, etc. are dropped (fail closed).
        //
        // egui 0.34: open_url moved from PlatformOutput to OutputCommand::OpenUrl
        // in the commands Vec. Filter in-place; fail closed on any unknown cmd shape.
        let blocked = ctx.output_mut(|o| {
            let mut blocked_url: Option<String> = None;
            o.commands.retain(|cmd| {
                if let egui::OutputCommand::OpenUrl(open) = cmd {
                    if !links::is_allowed(&open.url) {
                        blocked_url = Some(open.url.clone());
                        return false; // drop the command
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
