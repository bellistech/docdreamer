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
    /// Continuous-view body (front-matter stripped) — cached on load so it is
    /// not reallocated every frame while scrolling (the body is invariant
    /// between document loads).
    continuous_body: String,
    md_cache: CommonMarkCache,
    fullscreen: bool,
    zoom: f32,
    error: Option<String>,
    view_mode: ViewMode,
    /// Receiver for an in-flight async Open dialog. `Some` while the native
    /// file panel is showing; the worker thread sends the chosen path (or
    /// `None` if cancelled) and the UI loop drains it. Keeping the dialog off
    /// the UI thread is what stops the window from freezing while it is open.
    file_rx: Option<std::sync::mpsc::Receiver<Option<std::path::PathBuf>>>,
    /// Native menu events, forwarded by the muda event handler installed in
    /// [`Self::new`]. We own the channel (instead of polling muda's global
    /// one) because the handler must also wake the reactive event loop —
    /// see `new()` for the full story.
    #[cfg(target_os = "macos")]
    menu_rx: std::sync::mpsc::Receiver<muda::MenuEvent>,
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

        // Route native menu events through our own channel AND wake the event
        // loop the moment one fires. This app is reactive — egui only paints
        // on window events — and a menu key-equivalent like ⌘O is consumed by
        // the menu system (`performKeyEquivalent:`) before the window ever
        // sees a keystroke. With muda's default global channel (polled once
        // per frame in `ui()`), the Open event just sat there until some
        // unrelated event (mouse move…) happened to trigger a repaint — the
        // "File ▸ Open takes ~10 s" hang. The handler below runs on the main
        // thread at click time; `request_repaint()` wakes winit immediately,
        // so the event is drained on the very next frame.
        #[cfg(target_os = "macos")]
        let menu_rx = {
            let (tx, rx) = std::sync::mpsc::channel();
            let ctx = cc.egui_ctx.clone();
            muda::MenuEvent::set_event_handler(Some(move |ev: muda::MenuEvent| {
                let _ = tx.send(ev);
                ctx.request_repaint();
            }));
            rx
        };

        #[cfg(target_os = "macos")]
        let mac_menu = crate::menu::build();

        // Pre-warm the Open-panel XPC service so the *first* ⌘O is as fast
        // as every later one.
        #[cfg(target_os = "macos")]
        Self::prewarm_open_panel();

        let mut app = Self {
            doc: Document::default(),
            pager: Paginator::new("", DEFAULT_LINES_PER_PAGE),
            continuous_body: String::new(),
            md_cache: CommonMarkCache::default(),
            fullscreen: false,
            zoom: 1.0,
            error: None,
            view_mode: ViewMode::Continuous,
            file_rx: None,
            #[cfg(target_os = "macos")]
            menu_rx,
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
        // Cache the continuous-view body once per load — it is otherwise
        // recomputed (allocating a fresh String) on every repaint, which is
        // pure waste while scrolling.
        self.continuous_body = body_after_frontmatter(&doc.source);
        self.doc = doc;
        self.error = None;
    }

    fn open_path(&mut self, path: std::path::PathBuf) {
        match Document::from_path(&path) {
            Ok(doc) => self.load(doc),
            Err(e) => self.error = Some(format!("Could not open {}: {e}", path.display())),
        }
    }

    /// Spawn AppKit's out-of-process Open-panel service now so the *first*
    /// ⌘O doesn't pay its cold start.
    ///
    /// Since macOS 10.15 every `NSOpenPanel` is hosted by a separate XPC
    /// service process (`com.apple.appkit.xpc.openAndSavePanelService`);
    /// spawning that process and loading its file-provider plug-ins is why
    /// the first Open was multi-second while every later one was instant.
    /// Creating — and deliberately leaking — one panel at startup forces the
    /// spawn while the user is still reading the freshly opened document.
    /// Must be called on the main thread (AppKit requirement); `new()` runs
    /// there. The `unsafe` is two Objective-C messages to a system class,
    /// null-checked, inside an autorelease pool — same pattern rfd itself
    /// uses for these panels.
    #[cfg(target_os = "macos")]
    fn prewarm_open_panel() {
        use objc::runtime::Object;
        use objc::{class, msg_send, sel, sel_impl};
        objc::rc::autoreleasepool(|| unsafe {
            let panel: *mut Object = msg_send![class!(NSOpenPanel), openPanel];
            if !panel.is_null() {
                // Retain so the panel (and its service connection) outlives
                // the pool — keeping the service warm is the entire point.
                let _: *mut Object = msg_send![panel, retain];
            }
        });
    }

    /// Open the native file picker **without blocking the UI thread**.
    ///
    /// The synchronous `rfd::FileDialog::pick_file()` runs an `NSOpenPanel`
    /// modally on the calling thread; called from inside the eframe update loop
    /// that froze the window (and could stall for a second or more on the
    /// panel's first cold start). Instead we drive rfd's *async* panel — which
    /// presents as a non-blocking sheet via `beginSheetModalForWindow` — on a
    /// detached worker thread and hand the result back over a channel. The UI
    /// keeps painting the whole time.
    fn open_dialog(&mut self, ctx: &egui::Context) {
        // One panel at a time: if a pick is already in flight, ignore the
        // request (the sheet is already on screen).
        if self.file_rx.is_some() {
            return;
        }
        // Start in the current document's folder (or $HOME). Without an
        // explicit directory the panel opens on "Recents" — an iCloud-backed
        // smart view that can take seconds to enumerate on a cold start. A
        // plain local directory lists instantly, and opening a sibling file
        // is the common case anyway.
        let start_dir = self
            .doc
            .path
            .as_deref()
            .and_then(std::path::Path::parent)
            .filter(|p| p.is_dir())
            .map(std::path::Path::to_path_buf)
            .or_else(|| std::env::var_os("HOME").map(std::path::PathBuf::from));

        let (tx, rx) = std::sync::mpsc::channel();
        self.file_rx = Some(rx);
        let thread_ctx = ctx.clone();
        std::thread::spawn(move || {
            let mut dialog = rfd::AsyncFileDialog::new()
                .add_filter("Markdown", &["md", "markdown", "mdown", "mkd", "txt"]);
            if let Some(dir) = start_dir {
                dialog = dialog.set_directory(dir);
            }
            let picked =
                pollster::block_on(dialog.pick_file()).map(|handle| handle.path().to_path_buf());
            // Receiver gone (app closing) is fine — drop the result silently.
            let _ = tx.send(picked);
            // Wake the reactive event loop so the result is drained promptly.
            thread_ctx.request_repaint();
        });
        // Nudge the loop once now: the worker presents the panel by dispatching
        // to the main queue, and a pumping run loop drains that immediately
        // instead of relying on the dispatch wake-up alone.
        ctx.request_repaint();
    }

    /// Drain a completed async Open dialog, if any. Called once per frame.
    fn poll_open_dialog(&mut self) {
        let Some(rx) = &self.file_rx else { return };
        match rx.try_recv() {
            Ok(Some(path)) => {
                self.file_rx = None;
                self.open_path(path);
            }
            Ok(None) => {
                // User cancelled the panel.
                self.file_rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                // Still open — leave the receiver in place.
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                // Worker vanished without sending — clear so Open works again.
                self.file_rx = None;
            }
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

        // Drain native menu events (macOS only) — merge into the same intent
        // bools. Events arrive via the handler installed in `new()`, which has
        // already woken the event loop, so this drain runs at most one frame
        // after the click / key equivalent.
        #[cfg(target_os = "macos")]
        while let Ok(ev) = self.menu_rx.try_recv() {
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
            self.open_dialog(&ctx);
        }
        // Drain a completed async Open dialog (non-blocking).
        self.poll_open_dialog();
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
                    // Borrow the pre-stripped body (Continuous) or the current
                    // page (Paged) — no per-frame allocation either way.
                    let body_src: &str = match self.view_mode {
                        ViewMode::Continuous => &self.continuous_body,
                        ViewMode::Paged => self.pager.current_page(),
                    };
                    CommonMarkViewer::new().show(ui, &mut self.md_cache, body_src);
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
