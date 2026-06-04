# Doctor Dreamer's Mark Down Reader

**`docdreamer`** — a bare-bones, lightweight Markdown reader for macOS.
*("Doc" = **doctor** and **document**.)*

It opens a Markdown file and renders it — that's the whole job. Built in Rust on
[egui](https://github.com/emilk/egui)/eframe and rendered natively:
**no web view, no browser engine.**

A native macOS menu bar (App / File / Edit / Format / View / Window / Help) exposes
existing controls without adding window chrome — the reader still does one job.

## Controls

| Action                  | Menu (native bar)             | Shortcut / Gesture               |
| ----------------------- | ----------------------------- | -------------------------------- |
| Open file               | File ▸ Open…                 | ⌘O or drag-and-drop onto window  |
| Toggle Continuous/Paged | View ▸ Continuous / Paged    | —                                |
| Next page (Paged)       | —                             | → or Page Down                   |
| Previous page (Paged)   | —                             | ← or Page Up                     |
| First page (Paged)      | View ▸ Go to First Page      | ↑                                |
| Last page (Paged)       | View ▸ Go to Last Page       | ↓                                |
| Scroll                  | —                             | Trackpad / scroll wheel          |
| Zoom in                 | Format ▸ Increase Font Size  | ⌘= (same key as ⌘+)             |
| Zoom out                | Format ▸ Decrease Font Size  | ⌘-                               |
| Reset zoom              | Format ▸ Actual Size         | ⌘0                               |
| Pinch-to-zoom           | —                             | Two-finger trackpad pinch        |
| Full screen             | View ▸ Enter Full Screen     | F11 (or native green button)     |
| Close / Min / Zoom      | Window menu / App menu       | Native window buttons            |
| Help / controls         | Help ▸ Doctor Dreamer Help   | —                                |

You can also launch with a file: `docdreamer path/to/notes.md`. The last opened
file is remembered and reopened on the next launch.

## View modes

**Continuous** (default) — the entire front-matter-stripped document renders in
one scrollable area. YAML front-matter is hidden; thematic breaks (`---`) render
as horizontal rules rather than page splits.

**Paged** — the document is split into flip-able pages (see Pagination below).
Switch via View ▸ Paged or back via View ▸ Continuous. In Paged mode:
- ← / → or Page Up / Page Down step one page.
- ↑ jumps to the first page; ↓ jumps to the last page.
- The View ▸ Go to First/Last Page items are enabled only in Paged mode.

## Pagination

When in Paged mode, Doctor Dreamer splits a document into flip-able pages:

1. YAML front-matter (`---` … `---` at the top) is stripped and never shown as
   raw key/value content.
2. If the remaining content contains a *true CommonMark thematic break* — a `---`
   preceded by a blank line, or an ASCII form-feed (`\f`) — it splits there.
   A `---` under a paragraph line is a setext heading underline, **not** a split.
3. Otherwise it paginates by a fixed line budget (40 source lines per page),
   never breaking inside a fenced code block or pipe table.

## Build & run

```bash
make run        # debug run
make release    # optimized, size-stripped binary -> target/release/docdreamer
make check      # fmt-check + clippy (warnings = errors) + tests
make bundle     # build a macOS .app (needs: cargo install cargo-bundle)
```

Requires a stable Rust toolchain (`rustup`), pinned in `rust-toolchain.toml`.

## Design

A hard pass at Dieter Rams #10 — *as little design as possible*. The native menu
bar (#4 "understandable", #6 "honest") makes existing controls discoverable at zero
window-chrome cost. The reader still does one job.

## Security

All input is treated as hostile (see `src/document.rs`, `docs/threat-register.md`):

- File size is capped at 32 MiB (OOM guard).
- Only regular files are opened (no directories / devices).
- Invalid UTF-8 is decoded lossily — hostile bytes never panic the renderer.
- C0 control characters (except `\n` / `\t`) are stripped (NUL / escape-sequence
  smuggling defense).
- Unicode bidi and directional-format overrides (`U+200E/F`, `U+202A–202E`,
  `U+2066–2069`) are stripped — blocks Trojan Source / CVE-2021-42574 attacks
  where right-to-left overrides make a malicious link appear safe.
- Rendering is native egui — **no HTML, no web view, so no XSS surface.**
- Link-scheme allow-list: only `http`, `https`, and `mailto` are opened by the
  OS — `javascript:`, `file:`, `data:`, and everything else are silently dropped.
- Remote images cannot load: `egui_commonmark` is built without the `load-images`
  or `fetch` features, so `![](https://…)` renders as alt text at most.
- `muda` (native menu bar) is macOS-only and does not add new untrusted-input
  paths — menus act on already-loaded, already-sanitised state.

## Layout

```
docdreamer/
├── src/
│   ├── lib.rs          # library crate: GUI-free, testable logic
│   ├── document.rs     # load + validate (trust nothing)
│   ├── pagination.rs   # split source into pages + body_after_frontmatter
│   ├── links.rs        # fail-closed link-scheme allow-list
│   ├── menu.rs         # macOS-only native NSMenu bar (muda)
│   ├── app.rs          # eframe app: window + controls + view modes
│   └── main.rs         # native entry point
├── tests/              # integration tests
├── battle-plan.md      # S1 build plan (Warmonger format)
├── battle-plan-s2.md   # S2 battle plan
├── battle-plan-s3.md   # S3 battle plan (native menu, view modes, pinch)
└── Cargo.toml
```

## License

MIT © bellistech. See [`LICENSE`](LICENSE).
