# Changelog

All notable changes to Doctor Dreamer's Mark Down Reader are recorded here.

Format: [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).
Versioning: [Semantic Versioning](https://semver.org/) — pre-1.0, so minor bumps
may include breaking pagination behaviour changes if CommonMark correctness requires it.

---

## [Unreleased]

## [0.2.0] — in progress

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
