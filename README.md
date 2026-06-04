# Doctor Dreamer's Mark Down Reader

**`docdreamer`** — a bare-bones, lightweight Markdown reader for macOS.
*("Doc" = **doctor** and **document**.)*

No menus. No clutter. It opens a Markdown file and renders it — that's the whole
job. Built in Rust on [egui](https://github.com/emilk/egui)/eframe and rendered
natively: **no web view, no browser engine.**

## Controls

| Action             | Shortcut                         |
| ------------------ | -------------------------------- |
| Open file          | ⌘O                               |
| Next page          | → or Page Down                   |
| Previous page      | ← or Page Up                     |
| Scroll             | Trackpad / scroll wheel          |
| Full screen        | F11 (or the native green button) |
| Close / Min / Zoom | Native window buttons            |

You can also launch with a file: `docdreamer path/to/notes.md`.

## Pagination

Doctor Dreamer splits a document into flip-able pages:

1. If the file contains explicit breaks — a line that is exactly `---`, or an
   ASCII form-feed (`\f`) — it splits there.
2. Otherwise it paginates by a fixed line budget (40 source lines per page).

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
seven things (open, close, minimize, maximize, full screen, scroll, page) and
refuses to grow a feature list.

## Security

All input is treated as hostile (see `src/document.rs`):

- File size is capped at 32 MiB (OOM guard).
- Only regular files are opened (no directories / devices).
- Invalid UTF-8 is decoded lossily — hostile bytes never panic the renderer.
- C0 control characters (except `\n` / `\t`) are stripped (NUL / escape-sequence
  smuggling defense).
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
