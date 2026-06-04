# Doctor Dreamer's Mark Down Reader

**`docdreamer`** — a bare-bones, lightweight Markdown reader for macOS.
*("Doc" = **doctor** and **document**.)*

No menus. No clutter. It opens a Markdown file and renders it — that's the whole
job. Built in Rust on [egui](https://github.com/emilk/egui)/eframe and rendered
natively: **no web view, no browser engine.**

## Controls

| Action             | Shortcut / Gesture               |
| ------------------ | -------------------------------- |
| Open file          | ⌘O or drag-and-drop onto window  |
| Next page          | → or Page Down                   |
| Previous page      | ← or Page Up                     |
| Scroll             | Trackpad / scroll wheel          |
| Zoom in            | ⌘= (same key as ⌘+)             |
| Zoom out           | ⌘-                               |
| Reset zoom         | ⌘0                               |
| Full screen        | F11 (or the native green button) |
| Close / Min / Zoom | Native window buttons            |

You can also launch with a file: `docdreamer path/to/notes.md`. The last opened
file is remembered and reopened on the next launch.

## Pagination

Doctor Dreamer splits a document into flip-able pages:

1. YAML front-matter (`---` … `---` at the top) is stripped and never shown as
   raw key/value content.
2. If the remaining content contains a *true CommonMark thematic break* — a `---`
   preceded by a blank line, or an ASCII form-feed (`\f`) — it splits there.
   A `---` under a paragraph line is a setext heading underline, **not** a split.
3. Otherwise it paginates by a fixed line budget (40 source lines per page),
   never breaking inside a fenced code block or pipe table.

Scrolling moves *within* a page; → / ← flip *between* pages.

## Build & run

```bash
make run        # debug run
make release    # optimized, size-stripped binary -> target/release/docdreamer
make check      # fmt-check + clippy (warnings = errors) + tests
make bundle     # build a macOS .app (needs: cargo install cargo-bundle)
```

Requires a stable Rust toolchain (`rustup`), pinned in `rust-toolchain.toml`.

## Design

A hard pass at Dieter Rams #10 — *as little design as possible*. The reader does
a small set of things (open, drag-drop, close, minimize, zoom-window, full screen,
scroll, page, text-zoom, remember last file) and refuses to grow a feature list.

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

## Layout

```
docdreamer/
├── src/
│   ├── lib.rs          # library crate: GUI-free, testable logic
│   ├── document.rs     # load + validate (trust nothing)
│   ├── pagination.rs   # split source into pages
│   ├── app.rs          # eframe app: window + controls
│   └── main.rs         # native entry point
├── tests/              # integration tests
├── battle-plan.md      # the build plan (Warmonger format)
└── Cargo.toml
```

## License

MIT © bellistech. See [`LICENSE`](LICENSE).
