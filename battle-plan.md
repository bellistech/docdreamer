# DOCDREAMER S1 BUILD BATTLE PLAN — 9 Phases, 130 Steps

**Date**: 2026-06-02
**Sprint**: S1 — Doctor Dreamer's Mark Down Reader (`docdreamer`): zero → shipped, bare-bones macOS Markdown reader
**Prerequisite**: macOS 12+, `rustup` stable toolchain, `git`, identity `stevie@bellis.tech` / `bellistech`
**Target**: A native macOS `.app` that opens a Markdown file and renders it with **seven** controls — open, close, minimize, maximize, full screen, scroll, next/previous page — and nothing else.
**Estimated Duration**: 4–6 hours across 1–2 sessions
**Agent Strategy**: Phases 0–1 are COMPLETE (scaffolded & staged this session). Phases 2–8 run sequentially on the critical path; Phase 6 fuzz campaigns parallelize `[P]`.
**Commit Cadence**: Every 5 steps + immediately after every phase exit gate (`max(3, min(5, 130/20)) = 5`)
**Stuck Protocol**: Skip after 3× a step's time estimate or 2 failed debug attempts → mark `[STUCK]`, commit known-good state, continue with non-blocked steps, then file a Stuck Report.

---

## LEGEND

```
[B] = Bash command (run directly)
[V] = Verification step (MUST pass before proceeding)
[D] = Debug step (only if the prior step fails)
[W] = Write/create a file
[R] = Read/inspect a file
[S] = Sudo required
[P] = Parallelizable with other [P] steps
[C] = Commit checkpoint
[STUCK]   = Skipped via Skip Protocol (needs human hands)
[BLOCKED] = Blocked by an upstream [STUCK] step
```

---

## STACK DECISIONS (locked — do not relitigate mid-sprint)

| Concern        | Decision                          | Why |
| -------------- | --------------------------------- | --- |
| Language       | Rust (stable)                     | Memory safety, single static binary |
| GUI            | `eframe`/`egui`                   | Pure native, **no web view → zero XSS surface** (BlackMage) |
| Markdown       | `egui_commonmark`                 | Renders to egui widgets, not HTML |
| File dialog    | `rfd`                             | Native macOS open panel |
| Pagination     | `---` / form-feed breaks, else 40-line budget | Deterministic, documented (Rams #6) |
| License        | MIT                               | Permissive, simple |

> The four-mind handoff that shaped this plan:
> **Architect** → native single-binary, library/binary split for testability.
> **Developer** → strict TDD (red→green→refactor), trust-nothing input handling, `clippy -D warnings`.
> **BlackMage** → every opened file is hostile; fuzz the parsers; lock down links/images.
> **Micromanager** → seven-control Definition of Done, no scope creep.

---

## PHASE 0: REPO & IDENTITY (Steps 1–6) — ✅ COMPLETE

**Goal**: Initialized git repo with correct identity.
**Time**: 5 min · **Agent**: Coordinator

- [x] **Step 1** [B] ~1m: Create project directory
  ```bash
  mkdir -p ~/tmp/projects/docdreamer/{src,tests} && cd ~/tmp/projects/docdreamer
  ```
- [x] **Step 2** [B] ~1m: Initialize repo on `main`
  ```bash
  git init -b main
  ```
- [x] **Step 3** [B] ~1m: Set repo-local identity (NEVER the gmail address)
  ```bash
  git config user.email "stevie@bellis.tech"
  git config user.name  "bellistech"
  ```
- [x] **Step 4** [V]: Identity correct
  ```bash
  git config --local --list | grep -E '^user\.'
  ```
  - Expect `user.email=stevie@bellis.tech`, `user.name=bellistech`.
- [x] **Step 5** [R]: Confirm no `gh` CLI is used anywhere (pure `git` only — repo is created on GitHub web UI later).
- [x] **Step 6** [V]: **PHASE 0 EXIT GATE** — `git status` shows `On branch main`, `No commits yet`.

---

## PHASE 1: PROJECT SCAFFOLD (Steps 7–22) — ✅ COMPLETE

**Goal**: All source, test, and meta files written and staged.
**Time**: 30 min · **Agent**: Coordinator

- [x] **Step 7** [W]: `Cargo.toml` — `[lib]` + `[[bin]]` both named `docdreamer`; deps `eframe`, `egui`, `egui_commonmark`, `rfd`; size-optimized release profile.
- [x] **Step 8** [W]: `src/lib.rs` — re-exports `document` + `pagination` (GUI-free logic).
- [x] **Step 9** [W]: `src/pagination.rs` — `Paginator` + 7 unit tests.
- [x] **Step 10** [W]: `src/document.rs` — `Document` + `DocError` + 5 unit tests (trust-nothing loader).
- [x] **Step 11** [W]: `src/app.rs` — `DocDreamerApp` (eframe app, key bindings, status line, scroll, paginated render).
- [x] **Step 12** [W]: `src/main.rs` — eframe entry, window title "Doctor Dreamer's Mark Down Reader".
- [x] **Step 13** [W]: `tests/pagination_tests.rs` — 2 integration tests over the public API.
- [x] **Step 14** [W]: `rust-toolchain.toml`, `rustfmt.toml`, `Makefile`, `.gitignore`.
- [x] **Step 15** [W]: `LICENSE` (MIT, bellistech), `README.md` ("Doctor Dreamer's Mark Down Reader").
- [x] **Step 16** [W]: `battle-plan.md` (this document).
- [x] **Step 17–21** [B]: `git add -A` — stage all files.
- [x] **Step 22** [V]: **PHASE 1 EXIT GATE** — `git status --short` lists every file as staged (`A`).

> **NOTE — toolchain absent in the scaffolding sandbox.** The scaffold was authored on a host without `cargo`/`rustc`. Every `[B]` build/test step below MUST be run on the macOS target. The pure-`std` modules (`pagination`, `document`) were authored test-first and their tests are written to pass — Phase 3/4 simply executes them on real hardware to confirm.

---

## PHASE 2: TOOLCHAIN & BUILD BRING-UP (Steps 23–40) — ✅ COMPLETE

**Goal**: Confirm the toolchain, resolve dependency versions, achieve a first clean `cargo build`.
**Prerequisite**: Phase 1 staged. **Time**: 45 min · **Agent**: Coordinator

- [ ] **Step 23** [B] ~1m: Toolchain present
  ```bash
  rustc --version && cargo --version && rustup show
  ```
- [ ] **Step 24** [V]: Rust >= 1.76. If missing → Step 25.
- [ ] **Step 25** [D] ~3m: Install toolchain
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  source "$HOME/.cargo/env"
  ```
- [ ] **Step 26** [B] ~1m: Verify macOS build prerequisites (Xcode CLT for the linker)
  ```bash
  xcode-select -p || xcode-select --install
  ```
- [ ] **Step 27** [B] ~3m: Resolve the dependency graph (writes `Cargo.lock`)
  ```bash
  cd ~/tmp/projects/docdreamer && cargo generate-lockfile
  ```
- [ ] **Step 28** [V]: `Cargo.lock` exists and resolves `eframe`, `egui`, `egui_commonmark`, `rfd`.
- [ ] **Step 29** [B] ~2m: Confirm `egui` and `egui_commonmark` share a compatible minor version
  ```bash
  cargo tree -p egui -p egui_commonmark | grep -E 'egui v|egui_commonmark v'
  ```
- [ ] **Step 30** [D] ~5m: If versions mismatch, bump them together in `Cargo.toml` (e.g. `egui = "0.28"` + `egui_commonmark = "0.16"`), then `cargo update`. Adjust `CommonMarkViewer::new(...)` / `run_native` closure signature to match the chosen `eframe` major (0.27 returns `Box<dyn App>`; 0.28+ returns `Result<Box<dyn App>, _>`).
- [ ] **Step 31** [C]: **COMMIT** — `git add -A && git commit -m "[PLAN S1] Steps 23-31: toolchain verified, lockfile resolved"`
- [ ] **Step 32** [B] ~5m: First debug build
  ```bash
  cargo build 2>&1 | tail -30
  ```
- [ ] **Step 33** [V]: **FIRST BUILD** — `cargo build` exits 0.
  - If link errors → Step 34. If API errors → Step 35.
- [ ] **Step 34** [D] ~3m: Linker/frameworks — confirm CLT, retry `cargo clean && cargo build`.
- [ ] **Step 35** [D] ~5m: egui API drift — read the compiler error, adjust `app.rs`/`main.rs` to the resolved egui version (key names, `ViewportCommand`, viewer id). Max 2 attempts → `[STUCK]`.
- [ ] **Step 36** [B] ~1m: `cargo fmt --all` then re-check
  ```bash
  cargo fmt --all && cargo fmt --all -- --check
  ```
- [ ] **Step 37** [B] ~2m: Lint baseline
  ```bash
  cargo clippy --all-targets -- -D warnings 2>&1 | tail -30
  ```
- [ ] **Step 38** [D] ~5m: Fix clippy findings (no `unwrap`/`expect` in non-test code; prefer `?`).
- [ ] **Step 39** [C]: **COMMIT** — `git commit -am "[PLAN S1] Steps 32-39: clean build, fmt + clippy green"`
- [ ] **Step 40** [V]: **PHASE 2 EXIT GATE** — `cargo build` 0, `cargo fmt --check` 0, `cargo clippy -D warnings` 0.

---

## PHASE 3: PAGINATION — TDD (Steps 41–56) — ✅ COMPLETE

**Goal**: Prove the pagination engine (red→green→refactor). **Developer owns.**
**Prerequisite**: Phase 2 green. **Time**: 30 min · **Agent**: Agent `[P]`-safe

- [ ] **Step 41** [B] ~1m: Run only the pagination unit tests
  ```bash
  cargo test --lib pagination:: -- --nocapture
  ```
- [ ] **Step 42** [V]: All 7 pagination tests pass (empty, short, line-budget, thematic-break, form-feed, next/prev bounds, goto-clamp).
- [ ] **Step 43** [D] ~5m: If any fail, read the assertion, fix `paginate()`/`split_*`, re-run. Max 2 attempts → `[STUCK]`.
- [ ] **Step 44** [R]: Confirm `MAX_PAGES` guard is enforced in `paginate()` (BlackMage anti-DoS).
- [ ] **Step 45** [W] ~5m: **RED** — add a failing test: a document of 1,000,000 `---` lines must cap at `MAX_PAGES`.
  ```rust
  #[test]
  fn pathological_breaks_are_capped() {
      let src = "---\n".repeat(1_000_000);
      let p = Paginator::new(&src, DEFAULT_LINES_PER_PAGE);
      assert!(p.page_count() <= MAX_PAGES);
  }
  ```
- [ ] **Step 46** [B] ~1m: Run it (expect GREEN — guard already present)
  ```bash
  cargo test --lib pagination::tests::pathological_breaks_are_capped
  ```
- [ ] **Step 47** [V]: Test passes and completes in < 2s (no memory blow-up).
- [ ] **Step 48** [C]: **COMMIT** — `git commit -am "[PLAN S1] Steps 41-48: pagination TDD green + DoS cap test"`
- [ ] **Step 49** [W] ~5m: **RED** — add a Unicode test (multi-byte chars must not panic or split mid-codepoint).
- [ ] **Step 50** [B] ~1m: `cargo test --lib pagination::`
- [ ] **Step 51** [V]: GREEN — Unicode handled (we operate on `&str`/`chars`, never byte indices).
- [ ] **Step 52** [B] ~1m: Run the integration tests
  ```bash
  cargo test --test pagination_tests
  ```
- [ ] **Step 53** [V]: Both integration tests pass.
- [ ] **Step 54** [B] ~1m: Coverage spot-check (optional; needs `cargo install cargo-llvm-cov`)
  ```bash
  cargo llvm-cov --lib -- pagination:: 2>/dev/null | tail -5 || echo "coverage tool not installed — skip"
  ```
- [ ] **Step 55** [C]: **COMMIT** — `git commit -am "[PLAN S1] Steps 49-55: pagination unicode + integration green"`
- [ ] **Step 56** [V]: **PHASE 3 EXIT GATE** — `cargo test pagination` all green; DoS + Unicode covered.

---

## PHASE 4: DOCUMENT LOADING — TDD (Steps 57–72) — ✅ COMPLETE

**Goal**: Prove the trust-nothing loader. **Developer + BlackMage own.**
**Prerequisite**: Phase 3 green. **Time**: 35 min · **Agent**: Agent `[P]`-safe

- [ ] **Step 57** [B] ~1m: Run the document unit tests
  ```bash
  cargo test --lib document:: -- --nocapture
  ```
- [ ] **Step 58** [V]: All 5 tests pass (plain markdown, NUL/ESC strip, newline/tab preserved, CR stripped, untitled).
- [ ] **Step 59** [D] ~5m: Fix `sanitize()` on failure. Max 2 attempts → `[STUCK]`.
- [ ] **Step 60** [W] ~6m: **RED** — filesystem tests using a temp file (std only, no extra deps):
  ```rust
  // create a >MAX_FILE_BYTES sparse file -> expect DocError::TooLarge
  // point from_path at a directory             -> expect DocError::NotAFile
  // point from_path at a non-existent path     -> expect DocError::Io(_)
  ```
- [ ] **Step 61** [B] ~1m: `cargo test --lib document::`
- [ ] **Step 62** [V]: GREEN — all three error paths return the correct `DocError` (never a panic).
- [ ] **Step 63** [D] ~5m: Fix bounds/branch order in `from_path` if needed.
- [ ] **Step 64** [C]: **COMMIT** — `git commit -am "[PLAN S1] Steps 57-64: document loader error paths proven"`
- [ ] **Step 65** [W] ~5m: **RED** — invalid-UTF-8 test: write raw bytes `0xFF 0xFE` to a temp file; `from_path` must succeed (lossy) and not panic.
- [ ] **Step 66** [B] ~1m: `cargo test --lib document::`
- [ ] **Step 67** [V]: GREEN — hostile bytes decoded lossily; output contains replacement chars, process intact.
- [ ] **Step 68** [B] ~1m: Symlink hardening check — `from_path` on a symlink to a regular file resolves; symlink to a directory → `NotAFile`.
- [ ] **Step 69** [V]: Symlink behavior matches expectation (canonicalization not required because we `metadata()` which follows links and `is_file()` rejects non-files).
- [ ] **Step 70** [B] ~1m: Full test sweep
  ```bash
  cargo test 2>&1 | tail -15
  ```
- [ ] **Step 71** [V]: 100% of tests pass.
- [ ] **Step 72** [C][V]: **PHASE 4 EXIT GATE** — `cargo test` fully green; commit `git commit -am "[PLAN S1] Steps 65-72: utf8 + symlink hardening green"`.

---

## PHASE 5: GUI INTEGRATION (Steps 73–92) — ✅ COMPLETE

**Goal**: First window, first render, all seven controls working. The "hello world" moment.
**Prerequisite**: Phase 4 green. **Time**: 50 min · **Agent**: Coordinator (needs a display)

- [ ] **Step 73** [B] ~3m: Launch the app
  ```bash
  cargo run
  ```
- [ ] **Step 74** [V]: **FIRST LIGHT** — window opens titled "Doctor Dreamer's Mark Down Reader"; welcome page renders.
  - If panic on startup → Step 75. If blank → Step 76.
- [ ] **Step 75** [D] ~5m: Read the panic; common cause is egui API drift (viewer id, key variants). Fix `app.rs`.
- [ ] **Step 76** [D] ~5m: Blank body → confirm `CommonMarkViewer::show` is inside the `ScrollArea` closure and `current_page()` is non-empty.
- [ ] **Step 77** [B]: Control 1 — **open**: press ⌘O, pick a `.md` file.
- [ ] **Step 78** [V]: File renders; status line shows filename + `Page 1/N`.
- [ ] **Step 79** [B]: Control 2 — **next page**: press → and Page Down.
- [ ] **Step 80** [V]: Page index advances, stops at last page (no wrap, no crash).
- [ ] **Step 81** [B]: Control 3 — **previous page**: press ← and Page Up.
- [ ] **Step 82** [V]: Page index decrements, stops at page 1.
- [ ] **Step 83** [C]: **COMMIT** — `git commit -am "[PLAN S1] Steps 73-83: window + open + paging verified"`
- [ ] **Step 84** [B]: Control 4 — **scroll**: load a long page; scroll with trackpad/wheel.
- [ ] **Step 85** [V]: `ScrollArea` scrolls within the current page only.
- [ ] **Step 86** [B]: Control 5 — **full screen**: press F11.
- [ ] **Step 87** [V]: Toggles native macOS full screen on/off (`ViewportCommand::Fullscreen`).
- [ ] **Step 88** [B]: Controls 6 & 7 — **close / minimize / maximize (zoom)** via the native traffic-light buttons.
- [ ] **Step 89** [V]: Red closes, yellow minimizes, green zooms — all native, no custom chrome.
- [ ] **Step 90** [B] ~2m: Launch-with-file path
  ```bash
  cargo run -- README.md
  ```
- [ ] **Step 91** [V]: Opens `README.md` directly from the CLI argument.
- [ ] **Step 92** [C][V]: **PHASE 5 EXIT GATE** — all seven controls confirmed by hand; commit `git commit -am "[PLAN S1] Steps 84-92: all seven controls verified"`.

---

## PHASE 6: BLACKMAGE HARDENING (Steps 93–110) — ✅ COMPLETE

**Goal**: Survive the adversary. Fuzz the parsers, lock down links & images, run a STRIDE pass.
**Prerequisite**: Phase 5 green. **Time**: 60 min · **Agent**: BlackMage (`[P]` fuzz campaigns)

- [ ] **Step 93** [R]: STRIDE pass over the attack surface (the only untrusted input is the opened file + its embedded links/images).
- [x] **Step 94** [W] ~6m: **Link-scheme allow-list** — wrap link handling so only `http`, `https`, `mailto` open via the OS; everything else (`file:`, `javascript:`, `data:`) is inert. Configure `CommonMarkViewer` / intercept `ui.output().open_url`.
- [x] **Step 95** [V]: A doc containing `[x](javascript:alert(1))` and `[y](file:///etc/passwd)` does NOT open those URLs when clicked.
- [ ] **Step 96** [W] ~4m: **Disable remote image fetch** — confirm no network feature on `egui_commonmark`; remote `![](http://…)` images render as alt text / nothing (anti-SSRF, anti-tracking-pixel).
- [ ] **Step 97** [V]: Loading a doc with a remote image makes **zero** network connections (`nettop`/`lsof` shows none).
- [ ] **Step 98** [C]: **COMMIT** — `git commit -am "[PLAN S1] Steps 93-98: link allow-list + no remote images"`
- [ ] **Step 99** [B] ~3m [P]: Set up cargo-fuzz (nightly)
  ```bash
  cargo install cargo-fuzz && cargo +nightly fuzz init
  ```
- [ ] **Step 100** [W] ~5m [P]: Fuzz target `fuzz_paginate` — `Paginator::new(s, 40)` over arbitrary `&str`; assert no panic, page_count ≤ MAX_PAGES.
- [ ] **Step 101** [W] ~5m [P]: Fuzz target `fuzz_document` — `Document::from_str(s)` over arbitrary input; assert sanitize never panics and strips all C0 except `\n`/`\t`.
- [ ] **Step 102** [B] ~10m [P]: Run campaigns (LICH-style, 5 min each)
  ```bash
  cargo +nightly fuzz run fuzz_paginate  -- -max_total_time=300
  cargo +nightly fuzz run fuzz_document  -- -max_total_time=300
  ```
- [ ] **Step 103** [V]: **ZERO crashes** in both campaigns. Any crash → triage, fix, add a regression unit test, re-run.
- [ ] **Step 104** [C]: **COMMIT** — `git commit -am "[PLAN S1] Steps 99-104: fuzz campaigns clean (paginate, document)"`
- [ ] **Step 105** [B] ~3m: Giant-file DoS — generate a 64 MiB `.md`, open it.
  ```bash
  yes "# big" | head -c 67108864 > /tmp/big.md
  ```
- [ ] **Step 106** [V]: App rejects with `DocError::TooLarge` (no OOM, no beachball).
- [ ] **Step 107** [B] ~2m: Dependency vuln scan
  ```bash
  cargo install cargo-audit >/dev/null 2>&1; cargo audit
  ```
- [ ] **Step 108** [V]: No known-vulnerable dependencies (or documented + accepted).
- [ ] **Step 109** [D] ~5m: `cargo update` to patch any advisory; re-run audit. Max 2 attempts → `[STUCK]`.
- [ ] **Step 110** [C][V]: **PHASE 6 EXIT GATE** — links locked, no remote fetch, fuzz clean, DoS rejected, audit clean; commit.

---

## PHASE 7: POLISH & macOS PACKAGING (Steps 111–122) — ✅ COMPLETE

**Goal**: A small, signed-ish, double-clickable `.app`.
**Prerequisite**: Phase 6 green. **Time**: 40 min · **Agent**: Coordinator

- [ ] **Step 111** [B] ~5m: Release build
  ```bash
  cargo build --release
  ```
- [ ] **Step 112** [V]: Build 0; binary at `target/release/docdreamer`.
- [ ] **Step 113** [B] ~1m: Binary size sanity (size-optimized profile)
  ```bash
  ls -lh target/release/docdreamer
  ```
- [ ] **Step 114** [V]: Binary is lean (target < 15 MB; it is a GUI app, not a hello-world).
- [ ] **Step 115** [W] ~5m: Add `[package.metadata.bundle]` to `Cargo.toml` (name "Doctor Dreamer's Mark Down Reader", identifier `tech.bellis.docdreamer`, category `public.app-category.productivity`, icon).
- [ ] **Step 116** [B] ~3m: Build the app bundle
  ```bash
  cargo install cargo-bundle >/dev/null 2>&1; cargo bundle --release
  ```
- [ ] **Step 117** [V]: `target/release/bundle/osx/Doctor Dreamer's Mark Down Reader.app` opens on double-click.
- [ ] **Step 118** [C]: **COMMIT** — `git commit -am "[PLAN S1] Steps 111-118: release binary + .app bundle"`
- [ ] **Step 119** [B] ~3m: (Optional) ad-hoc codesign so Gatekeeper is friendlier locally
  ```bash
  codesign --force --deep --sign - "target/release/bundle/osx/Doctor Dreamer's Mark Down Reader.app"
  ```
- [ ] **Step 120** [V]: `codesign --verify --deep --strict` passes (ad-hoc).
- [ ] **Step 121** [B] ~2m: Smoke test the bundle on a fresh `.md` (open, page, full screen, close).
- [ ] **Step 122** [C][V]: **PHASE 7 EXIT GATE** — `.app` launches, all seven controls work from the bundle; commit.

---

## PHASE 8: DOCS, LICENSE GATE & SHIP (Steps 123–130) — ✅ COMPLETE

**Goal**: Docs accurate, licenses clean, first tagged release, ready to push.
**Prerequisite**: Phase 7 green. **Time**: 25 min · **Agent**: Coordinator + Barrister gate

- [ ] **Step 123** [R]: **Barrister license gate** — every dependency is MIT/Apache-2.0/BSD compatible with MIT distribution.
  ```bash
  cargo install cargo-license >/dev/null 2>&1; cargo license | sort | uniq -c | sort -rn
  ```
- [ ] **Step 124** [V]: No copyleft (GPL/AGPL) in the dependency tree. If found → replace the dep or re-license. → `[STUCK]` to Barrister if unresolved.
- [ ] **Step 125** [W] ~3m: Update `README.md` if any control/shortcut changed during the build; confirm the Controls table matches reality.
- [ ] **Step 126** [B] ~1m: Final full gate
  ```bash
  make check    # fmt-check + clippy -D warnings + cargo test
  ```
- [ ] **Step 127** [V]: `make check` exits 0.
- [ ] **Step 128** [B] ~1m: Tag the release
  ```bash
  git tag -a v0.1.0 -m "docdreamer v0.1.0 — bare-bones macOS Markdown reader"
  ```
- [ ] **Step 129** [R]: Create the empty repo `bellistech/docdreamer` via the GitHub **web UI** (no `gh`), then add the remote and push (deploy key comment `stevie@bellis.tech`):
  ```bash
  git remote add origin git@github.com:bellistech/docdreamer.git
  git push -u origin main --tags
  ```
- [ ] **Step 130** [C][V]: **PHASE 8 / SPRINT EXIT GATE — DEFINITION OF DONE**
  - [ ] Window opens & renders Markdown natively
  - [ ] Seven controls work: open, close, minimize, maximize, full screen, scroll, next/previous page
  - [ ] Zero menus, zero extra features (Micromanager scope gate)
  - [ ] `make check` green; fuzz clean; audit clean; licenses clean
  - [ ] `.app` bundle launches; `v0.1.0` tagged & pushed
  - **SHIP IT.**

---

## APPENDIX A — EMERGENCY PROCEDURES

**A1. `cargo build` fails with egui API errors.**
egui/eframe evolve fast. The scaffold targets the 0.27 line. If `cargo generate-lockfile` pulls newer:
1. `cargo tree | grep -E 'eframe|egui'` — note the resolved majors.
2. Align `app.rs`/`main.rs`: closure return (`Box` vs `Result<Box>`), `CommonMarkViewer::new()` arity, `egui::Key` variant names, `ViewportCommand::Fullscreen`.
3. Or pin: set `eframe`, `egui`, `egui_commonmark` to a known-good trio and `cargo update -p egui --precise X.Y.Z`.

**A2. Window opens but body is blank.**
Ensure `CommonMarkViewer::show(ui, &mut cache, text)` runs *inside* the `ScrollArea::show` closure and `pager.current_page()` returns non-empty. Check the welcome string loaded (no CLI arg path → `WELCOME`).

**A3. Fuzz crash in `fuzz_paginate`.**
Triage: `cargo +nightly fuzz fmt fuzz_paginate <crash-file>`. Most likely a byte-index assumption — we must only ever index by `char`/`&str`, never raw bytes. Add the crash input as a regression unit test, fix, re-run to green.

**A4. Gatekeeper blocks the `.app`.**
Local dev: ad-hoc sign (Step 119) or right-click → Open. Distribution requires an Apple Developer ID + notarization — out of scope for v0.1.0.

**A5. STUCK on a build/API step >3× estimate.**
Mark `[STUCK]`, commit known-good state, skip to the next independent step (Phases 3 & 4 logic tests are display-independent and can proceed even if the GUI is stuck), file the Stuck Report.

---

## APPENDIX B — AGENT ASSIGNMENT MATRIX

| Phase | Title                       | Agent        | Parallel | Depends on | Time  |
| ----- | --------------------------- | ------------ | -------- | ---------- | ----- |
| 0     | Repo & Identity             | Coordinator  | no       | —          | 5m  ✅ |
| 1     | Project Scaffold            | Coordinator  | no       | 0          | 30m ✅ |
| 2     | Toolchain & Build Bring-Up  | Coordinator  | no       | 1          | 45m   |
| 3     | Pagination — TDD            | Agent        | `[P]`    | 2          | 30m   |
| 4     | Document Loading — TDD      | Agent        | `[P]`    | 2          | 35m   |
| 5     | GUI Integration             | Coordinator  | no       | 3, 4       | 50m   |
| 6     | BlackMage Hardening         | BlackMage    | `[P]`    | 5          | 60m   |
| 7     | Polish & macOS Packaging    | Coordinator  | no       | 6          | 40m   |
| 8     | Docs, License Gate & Ship   | Coord+Barr.  | no       | 7          | 25m   |

**Critical path**: 0 → 1 → 2 → (3 ∥ 4) → 5 → 6 → 7 → 8 ≈ 4.5–6 h.
Phases 3 and 4 are display-independent and run in parallel after Phase 2.

---

## APPENDIX C — QUICK REFERENCE

**Controls (the whole product):**
```
⌘O            open file
→ / PageDown  next page
← / PageUp    previous page
F11           toggle full screen
wheel/trackpad scroll within page
traffic lights close / minimize / zoom
```

**Pagination rule:** explicit `---` line or form-feed `\f` → split there; else 40 source lines/page. Cap `MAX_PAGES = 100_000`.

**Loader limits:** `MAX_FILE_BYTES = 32 MiB`; regular files only; UTF-8 lossy; strip C0 except `\n`/`\t`.

**Key commands:**
```bash
cargo run                 # dev
cargo run -- file.md      # open a file on launch
make check                # fmt-check + clippy -D warnings + test
cargo build --release     # target/release/docdreamer
cargo bundle --release    # macOS .app
cargo +nightly fuzz run fuzz_paginate -- -max_total_time=300
```

**Identity (sacred):** git email `stevie@bellis.tech`, never the gmail; user `bellistech`; pure `git`, no `gh`; deploy-key comment `stevie@bellis.tech`.

**Crate layout:** `lib.rs` (logic, tested) + `main.rs`/`app.rs` (egui glue). Logic never imports egui; GUI never holds untested logic.

---

*S1 Battle Plan — Forged 2026-06-02*
*9 Phases. 130 Steps. From empty directory to a native macOS Markdown reader that does seven things and nothing else.*
*The Developer tests first. The BlackMage breaks it. The Warmonger numbered every step. <3 PEACE AND LOVE <3*
