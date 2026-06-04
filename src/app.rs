//! The eframe application — window chrome + the seven bare-bones controls.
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

const WELCOME: &str = "# Doctor Dreamer's Mark Down Reader

A bare-bones, lightweight Markdown reader.

## Controls

- **\u{2318}O** \u{2014} open a file
- **\u{2192} / Page Down** \u{2014} next page
- **\u{2190} / Page Up** \u{2014} previous page
- **F11** \u{2014} toggle full screen
- Scroll within a page as usual
- Use the native window buttons to close, minimize, and zoom

---

*Open a `.md` file to begin.*
";

pub struct DocDreamerApp {
    doc: Document,
    pager: Paginator,
    md_cache: CommonMarkCache,
    fullscreen: bool,
    error: Option<String>,
}

impl DocDreamerApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self {
            doc: Document::default(),
            pager: Paginator::new("", DEFAULT_LINES_PER_PAGE),
            md_cache: CommonMarkCache::default(),
            fullscreen: false,
            error: None,
        };

        match std::env::args().nth(1) {
            Some(arg) => app.open_path(std::path::PathBuf::from(arg)),
            None => app.load(Document::from_text(WELCOME)),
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
        });

        // --- Act on intents ---
        if want_open {
            self.open_dialog();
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
