//! Native macOS top-of-screen menu bar (NSMenu) via `muda`. macOS-only;
//! on other targets this module is not compiled and the app is menu-less
//! (keyboard shortcuts still work). All menu state lives here.
#![cfg(target_os = "macos")]

use muda::{
    accelerator::{Accelerator, Code, Modifiers},
    CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu,
};

// Custom item ids — matched in the eframe update loop.
pub const ID_OPEN: &str = "file.open";
pub const ID_COPY_SOURCE: &str = "edit.copy_source";
pub const ID_FONT_INC: &str = "format.font.inc";
pub const ID_FONT_DEC: &str = "format.font.dec";
pub const ID_FONT_RESET: &str = "format.font.reset";
pub const ID_VIEW_CONTINUOUS: &str = "view.continuous";
pub const ID_VIEW_PAGED: &str = "view.paged";
pub const ID_FIRST_PAGE: &str = "view.first";
pub const ID_LAST_PAGE: &str = "view.last";
pub const ID_HELP: &str = "help.controls";

/// Owns the menu bar so it isn't dropped (dropping tears down the NSMenu).
pub struct MacMenu {
    _menu: Menu,
    pub continuous: CheckMenuItem,
    pub paged: CheckMenuItem,
    pub first: MenuItem,
    pub last: MenuItem,
}

impl MacMenu {
    /// Reflect current view mode into the menu each frame (cheap).
    pub fn sync(&self, paged_active: bool) {
        self.continuous.set_checked(!paged_active);
        self.paged.set_checked(paged_active);
        self.first.set_enabled(paged_active);
        self.last.set_enabled(paged_active);
    }
}

/// Build the full menu bar and install it as the application main menu.
/// Call from `DocDreamerApp::new()` — NSApplication already exists at that point.
pub fn build() -> MacMenu {
    let menu = Menu::new();

    // App menu (bold, app name) — idiomatic macOS: About + hide/quit live here.
    let about_md = muda::AboutMetadata {
        name: Some("Doctor Dreamer's Mark Down Reader".into()),
        version: Some(env!("CARGO_PKG_VERSION").into()),
        copyright: Some("© 2026 bellistech".into()),
        ..Default::default()
    };
    let app_m = Submenu::new("Doctor Dreamer", true);
    app_m
        .append_items(&[
            &PredefinedMenuItem::about(Some("About Doctor Dreamer"), Some(about_md)),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::quit(None),
        ])
        .expect("app menu append");

    // File menu — Open + Close.
    let open = MenuItem::with_id(
        ID_OPEN,
        "Open\u{2026}",
        true,
        Some(Accelerator::new(Some(Modifiers::SUPER), Code::KeyO)),
    );
    let file_m = Submenu::new("File", true);
    file_m
        .append_items(&[
            &open,
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::close_window(None),
        ])
        .expect("file menu append");

    // Edit menu — "Copy Source" copies the raw Markdown source to the clipboard.
    // Note: the OS predefined copy: action does not integrate with egui's internal
    // text-selection system, so we use a custom item. For in-document text selection,
    // click-drag to select then press Cmd-C (keyboard shortcut, handled by egui).
    let copy_source = MenuItem::with_id(ID_COPY_SOURCE, "Copy Source", true, None);
    let edit_m = Submenu::new("Edit", true);
    edit_m.append(&copy_source).expect("edit menu append");

    // Format menu — font-size trio.
    let inc = MenuItem::with_id(
        ID_FONT_INC,
        "Increase Font Size",
        true,
        Some(Accelerator::new(Some(Modifiers::SUPER), Code::Equal)),
    );
    let dec = MenuItem::with_id(
        ID_FONT_DEC,
        "Decrease Font Size",
        true,
        Some(Accelerator::new(Some(Modifiers::SUPER), Code::Minus)),
    );
    let reset = MenuItem::with_id(
        ID_FONT_RESET,
        "Actual Size",
        true,
        Some(Accelerator::new(Some(Modifiers::SUPER), Code::Digit0)),
    );
    let format_m = Submenu::new("Format", true);
    format_m
        .append_items(&[&inc, &dec, &reset])
        .expect("format menu append");

    // View menu — checkable Continuous/Paged pair + first/last page + full screen.
    let continuous = CheckMenuItem::with_id(ID_VIEW_CONTINUOUS, "Continuous", true, true, None);
    let paged = CheckMenuItem::with_id(ID_VIEW_PAGED, "Paged", true, false, None);
    let first = MenuItem::with_id(
        ID_FIRST_PAGE,
        "Go to First Page",
        false, // enabled only in Paged mode
        Some(Accelerator::new(Some(Modifiers::SUPER), Code::ArrowUp)),
    );
    let last = MenuItem::with_id(
        ID_LAST_PAGE,
        "Go to Last Page",
        false, // enabled only in Paged mode
        Some(Accelerator::new(Some(Modifiers::SUPER), Code::ArrowDown)),
    );
    let view_m = Submenu::new("View", true);
    view_m
        .append_items(&[
            &continuous,
            &paged,
            &PredefinedMenuItem::separator(),
            &first,
            &last,
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::fullscreen(None),
        ])
        .expect("view menu append");

    // Window menu — Minimize + Zoom.
    let window_m = Submenu::new("Window", true);
    window_m
        .append_items(&[
            &PredefinedMenuItem::minimize(None),
            &PredefinedMenuItem::maximize(None),
        ])
        .expect("window menu append");

    // Help menu.
    let help_item = MenuItem::with_id(ID_HELP, "Doctor Dreamer Help", true, None);
    let help_m = Submenu::new("Help", true);
    help_m.append(&help_item).expect("help menu append");

    // Assemble in macOS menu-bar order and install.
    menu.append_items(&[
        &app_m, &file_m, &edit_m, &format_m, &view_m, &window_m, &help_m,
    ])
    .expect("menu bar append");
    menu.init_for_nsapp();

    MacMenu {
        _menu: menu,
        continuous,
        paged,
        first,
        last,
    }
}
