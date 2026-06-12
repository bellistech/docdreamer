# Changelog

All notable changes to Doctor Dreamer's Mark Down Reader are recorded here.

Format: [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).
Versioning: [Semantic Versioning](https://semver.org/) — pre-1.0, so minor bumps
may include breaking pagination behaviour changes if CommonMark correctness requires it.

---

## [Unreleased]

### Fixed
- **Menu actions (and ⌘O) fire instantly instead of after a multi-second
  stall.** Root cause of the "File ▸ Open takes ~10 s" hang: the app is
  reactive (egui repaints only on window events), but a menu key-equivalent
  like ⌘O is consumed by the menu system before the window ever sees a
  keystroke. The muda `MenuEvent` then sat in a global channel that was only
  polled once per frame — i.e. until some unrelated event (a mouse move)
  happened to trigger a repaint. A muda event handler now forwards menu events
  into an app-owned channel **and calls `request_repaint()`**, so the loop
  wakes and handles the event on the very next frame. This affected every
  native menu item (Open, Copy Source, font size, view toggles, Help), all of
  which are now immediate.
- **Open… panel starts in the current document's folder** (or `$HOME`) instead
  of the default "Recents" view — a smart folder that iCloud Drive can take
  seconds to enumerate on a cold start. A local directory lists instantly, and
  opening a sibling file is the common case anyway.
- **The first Open… is now as fast as every later one.** Since macOS 10.15 the
  open panel is hosted out-of-process (`openAndSavePanelService` XPC); the
  first panel of the app's lifetime paid for spawning that service and loading
  its file-provider plug-ins, so the first ⌘O lagged while subsequent ones were
  instant. The service is now pre-warmed at startup by creating (and retaining)
  an `NSOpenPanel` before the first frame — verified: the service process now
  appears at launch instead of on first use. Uses the `objc` crate already in
  the tree via rfd; no new crates.
- **Open… no longer freezes the window.** The native file picker was driven by
  the synchronous `rfd::FileDialog::pick_file()`, which runs an `NSOpenPanel`
  modally on the UI thread from inside the eframe update loop — the window
  stopped repainting (and could beachball for a second on the panel's first
  cold start) until a file was chosen. It now uses rfd's async picker, which
  presents as a non-blocking sheet (`beginSheetModalForWindow`) driven on a
  detached worker thread; the result returns over a channel and is drained on
  the next frame. The window keeps painting while the panel is open. Only one
  panel can be in flight at a time.

### Performance
- **Continuous view stops reallocating every frame.** The front-matter-stripped
  body was rebuilt (`lines().collect()` + `join`) on every repaint — pure waste
  while scrolling, since the body is invariant between document loads. It is now
  computed once per load and cached, so the scroll hot path only borrows it.

### Internal
- `pollster` promoted to a direct dependency to drive the async dialog future.
  It was already in the tree (rfd depends on it), so the build graph and
  `THIRD_PARTY.json` are unchanged.

## [0.3.0] — 2026-06-04

### Added
- **Native macOS menu bar** — App / File / Edit / Format / View / Window / Help
  via [`muda`](https://github.com/tauri-apps/muda) 0.15 (pure Rust, objc2 under
  the hood). The menu bar lives at the top of the screen, not inside the window
  (zero window-chrome cost). Predefined items (About, Quit, Copy, Minimize, …)
  are handled natively; custom items merge into the existing intent-bool pipeline
  so a menu click and its key-equivalent collapse to one action per frame (S3).
- **Continuous (default) view** — the entire front-matter-stripped document now
  renders in one `ScrollArea` with a visible scrollbar. YAML front-matter is
  still hidden; thematic breaks render as `<hr>` rules, not page splits (S3).
- **Opt-in Paged view** — toggle via View ▸ Continuous / View ▸ Paged. In Paged
  mode the document is split as before. The View menu check-marks reflect the
  active mode each frame (S3).
- **↑ first page / ↓ last page** (Paged mode only) — arrow keys jump to the
  first and last pages; View ▸ Go to First/Last Page expose the same actions
  with ⌘↑ / ⌘↓ accelerators. In Continuous mode, ↑/↓ scroll natively (S3).
- **Trackpad pinch-to-zoom** — winit 0.30's macOS magnify gesture maps to
  `InputState::zoom_delta()`; no Swift, no Objective-C. Shares the same 0.5–4.0×
  clamp and `set_zoom_factor` path as ⌘= / ⌘- / ⌘0 (S3).
- `Paginator::first()` / `Paginator::last()` — thin helpers over the existing
  index; TDD red→green, tested alongside the existing `goto` suite (S3).
- `body_after_frontmatter()` in `pagination.rs` — reuses `frontmatter_end()`;
  Continuous and Paged share one front-matter rule (S3).
- Format menu (`⌘=` / `⌘-` / `⌘0`) and Help menu (loads the WELCOME / controls
  page) complete the seven-menu bar (S3).

### Changed
- **Default view is now Continuous** (was always-paged in v0.2.0). Paged mode
  remains one menu click away (S3).
- Status line shows "Continuous" in Continuous mode; "Page N/M" in Paged mode (S3).
- WELCOME / controls page updated: view toggle, ↑/↓ jumps, pinch-to-zoom (S3).

### Security
- `muda` / objc2 deps are macOS-only (`[target.'cfg(target_os = "macos")']`);
  the Linux library build never pulls them. No new untrusted-input path: menus
  act on already-loaded, already-sanitised state. `cargo audit` clean (S3).
- `THIRD_PARTY.json` regenerated to include muda + its objc2 transitive deps (S3).

### Release metrics
- Binary: 4.4 MB (same size class as v0.2.0)
- Tests: 34 lib + 4 bin + 2 integration = 40 total (was 33 lib + 2 integration)

## [0.2.0] — 2026-06-03

### Added
- **Drag-and-drop** to open: drop a `.md` file onto the window (S2-3).
- **Zoom control** — ⌘= / ⌘- / ⌘0 (0.5–4.0×, 1.1 step per keypress) (S2-5).
- **macOS document-type registration** — `CFBundleDocumentTypes` for `.md` /
  `.markdown` / `.mdown` / `.mkd`; "Open With" and default-handler assignment
  now work in Finder (S2-2).
- **Block-aware line pagination** — the 40-line budget never cuts inside a
  fenced code block or a pipe table (S2-12).
- **Last-file persistence** — on next launch, the last opened file is
  automatically reopened (S2-14, eframe `persistence` + `accesskit` features).
- **AccessKit / VoiceOver** — enabled via eframe `accesskit` feature (S2-11).
- `THIRD_PARTY.json` — machine-readable attribution for all bundled dependencies;
  `make third-party` to regenerate (S2-9).
- CI `fuzz-build` job (nightly) ensures fuzz targets compile against API changes (S2-8).

### Fixed
- **Trojan Source bidi override** (CVE-2021-42574): `sanitize()` now also strips
  `Cf`-category Unicode bidi controls (`U+200E/F`, `U+202A–202E`, `U+2066–2069`);
  `char::is_control()` is `Cc`-only and silently missed these (S2-1, DD-2026-006).
- **`---` pagination ambiguity**: only a *true CommonMark thematic break* (blank
  line above the `---`) splits pages. A `---` under a text line is a setext H2
  underline; a leading `---`…`---` block is YAML front-matter (hidden, not
  shown as raw YAML). Trailing thematic breaks no longer produce phantom blank
  pages (S2-4).

### Removed
- Dead `fuzz_target_1.rs` stub (the default `cargo fuzz init` template, replaced
  by `fuzz_document` and `fuzz_paginate`) (S2-6).

## [0.1.1] — 2026-06-03

### Fixed
- Same as 0.2.0 "Fixed" section above (S2-1, S2-4 security patch).

### Removed
- Same as 0.2.0 "Removed" section above (S2-6).

## [0.1.0] — 2026-06-02

Initial release. Native macOS Markdown reader built on egui/eframe 0.34.

### Features
- Open `.md` files via ⌘O or command-line argument.
- Two-mode pagination: explicit thematic-break splits (`---` / form-feed) or
  40-line budget fallback.
- Scrollable pages via egui `ScrollArea`.
- Full-screen toggle (F11).
- Security spine: 32 MiB OOM cap, regular-file-only loader, lossy UTF-8
  decode, C0 control-char strip, `MAX_PAGES` DoS cap, fail-closed link
  allow-list (only `http` / `https` / `mailto`), no remote image loading
  (`egui_commonmark` built without `fetch` / `load-images`).
- CI: `cargo fmt` + `cargo clippy -D warnings` + `cargo test` + `cargo-deny`
  (advisories / licenses / bans / sources) + daily `cargo-audit` CVE scan.
- macOS `.app` bundle + DMG, ad-hoc codesigned.
