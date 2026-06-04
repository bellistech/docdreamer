# S3 — NATIVE MENU BAR · CONTINUOUS/PAGED VIEW · PINCH-ZOOM — BATTLE PLAN

**Date**: 2026-06-03
**Sprint**: S3 — Native macOS menu bar, continuous-scroll default with opt-in paging, trackpad pinch-to-zoom
**Prerequisite**: v0.2.0 shipped, `main` green, `make check` passes (fmt-check + clippy `-D warnings` + tests)
**Target**: docdreamer gains (1) a **native top-of-screen macOS menu bar** — App / File / Edit / Format / View / Window / Help (About lives in the App menu, macOS-idiomatic); (2) a **single-page continuous-scroll view by default** with an **opt-in Paged mode** where **↑ jumps to page 1** and **↓ jumps to the final page**; (3) **font zoom** in the Format menu plus **trackpad pinch-to-zoom** — all without breaking the security spine or the cross-platform (Linux) library build.
**Estimated Duration**: 6–8 hours across 1–2 sessions
**Agent Strategy**: Mostly sequential (Phase 1 muda spike de-risks everything downstream and MUST land first). Phases 2–4 (view modes, zoom) are GUI-logic and partly parallelizable once Phase 1's menu plumbing exists; Phase 5 (populate menus) depends on 1–4; Phases 6–7 are sequential close-out.
**Commit Cadence**: Every **5 steps** — `commit_interval = max(3, min(5, 175/20)) = 5`. Also commit after every phase exit gate, before every `[STUCK]` skip, after each new test file goes red→green.
**Stuck Protocol**: Skip a step after **3× its time estimate** or **2 failed debug attempts**. Log a `[STUCK]` marker with symptom / attempted / needs, commit known-good state, then scan forward for the next non-dependent step. Mark dependent steps `[BLOCKED]`. Produce a STUCK REPORT when non-blocked work is exhausted.

---

## LEGEND

```
[B] = Bash command (run directly)
[V] = Verification step (MUST pass before proceeding)
[D] = Debug step (only if the prior step fails)
[W] = Write / create / edit a file
[R] = Read / inspect a file
[S] = Sudo required          (none expected this sprint)
[P] = Parallelizable with other [P] steps
[C] = Commit checkpoint
[STUCK]   = Step skipped via Skip Protocol (needs human)
[BLOCKED] = Step blocked by an upstream [STUCK] step
~Xm / ~Xs = expected wall-clock time for the step
```

---

## SITUATION REPORT

`docdreamer` is a native macOS Markdown reader on egui/eframe **0.34.3** (winit **0.30.13**, egui_commonmark 0.23, rfd 0.14), ~1958 LOC, MIT, size-stripped to ~4 MB. The `lib`/`bin` split is sound: `document.rs` (hostile-input loader: 32 MiB cap, regular-file-only, lossy UTF-8, C0 + Unicode-bidi strip), `pagination.rs` (deterministic page split, `MAX_PAGES` DoS cap), `links.rs` (fail-closed http/https/mailto allow-list), and the egui glue in `app.rs` + `main.rs`. CI runs fmt + clippy(`-D warnings`) + tests + cargo-deny + a **daily** cargo-audit, and the library compiles GUI-free on Linux.

**Three asks, three realities:**

1. **"Top of screen menu bar (File/Edit/Format/View/Window/Help/About)."** "Top of screen" = the **macOS global menu bar** beside the  menu — *not* an in-window toolbar. egui's `menu::bar` renders **inside the window**, so it cannot satisfy this. The native bar is `NSMenu`. We reach it from **pure Rust** via the **`muda`** crate (the same menu crate Tauri uses; objc2 under the hood — objc2 0.5/0.6 are *already* in our tree transitively). **No Swift, no Objective-C source file.** This is the highest-risk integration (eframe owns the winit event loop), so **Phase 1 is a spike that proves one native menu item fires before we build all seven menus.**

2. **"Single page with scroll bar by default, option for paging."** Today docdreamer is **always** paginated. The ask **flips the default**: render the whole (front-matter-stripped) body in one `ScrollArea` (Continuous), and make page-flipping **opt-in** (Paged). In Paged mode we add the requested **↑ = first page, ↓ = final page** (idiomatic ⌘↑ / ⌘↓ as the menu key-equivalents; plain ↑ / ↓ only when Paged is active so Continuous scrolling is untouched).

3. **"Font size increase/decrease/zoom + touchpad finger zoom."** ⌘+ / ⌘− / ⌘0 already work via `ctx.set_zoom_factor()`. We surface them in the **Format** menu and add **trackpad pinch** by reading `ctx.input(|i| i.zoom_delta())` — winit 0.30 already delivers the macOS magnify gesture and egui-winit 0.34 already maps it to `Event::Zoom`. **Pure Rust.**

**The minimalism tension (flagged honestly — the council advises, Muck decides):** the README opens with *"No menus. No clutter."* and the design ethos is Dieter Rams #10, *"as little design as possible."* A seven-menu bar is a real philosophical pivot. The defensible framing: on macOS a **native menu bar makes existing functions *discoverable*** (open, zoom, view mode, full screen, help) where today they are hidden keyboard shortcuts — arguably *more* Rams-honest (#6 "honest", #4 "understandable") than invisible chords, and it costs **zero window chrome** because it lives outside the window. We are not adding new capability so much as exposing what exists. Still: this is a deliberate identity change. See **Decisions for Muck**.

**Security posture:** unchanged surface. The only new attack surface is one dependency (`muda`) → Barrister license gate (muda is MIT/Apache-2.0 — compatible), `cargo-deny` pass, `cargo-audit` pass, and a `THIRD_PARTY.json` regen. Menus operate on already-loaded, already-sanitized state; no new untrusted input path.

---

## DECISIONS FOR MUCK (resolve before/at Phase 1 gate)

1. **Native bar (recommended) vs in-window bar.** This plan builds the **native top-of-screen `NSMenu` via `muda`** because you said *"top of screen."* If Phase 1's spike proves too costly, the documented fallback is egui's in-window `menu::bar` (ships in ~1 phase, cross-platform, but sits *inside* the window — not "top of screen"). *Recommendation: native; fall back only if the Phase 1 gate fails twice.*
2. **"About" placement.** macOS convention puts **About** under the bold **App menu** (next to ), not as its own top-level menu. This plan does that. If you want a literal standalone **About** menu too, it's a one-line add (noted at Step 138). *Recommendation: App-menu About (idiomatic).*
3. **Default view = Continuous.** This changes shipped v0.2.0 behavior (always-paged → scroll-by-default). Confirmed by your spec ("by default"). Paged stays one keystroke / menu click away. *Recommendation: ship Continuous default.*
4. **Edit menu is necessarily thin.** A read-only reader has no editing; Edit offers **Copy** + **Select All** (best-effort on selectable rendered text). *Recommendation: include them as predefined items; don't over-build.*

---

## PHASE 0: ENVIRONMENT & BASELINE VERIFICATION (Steps 1–12)

**Goal**: Prove a clean green baseline on this worktree before changing anything, and capture the pre-S3 state.
**Prerequisite**: On branch `claude/adoring-noether-4a1b70`, worktree clean.
**Time**: 15 minutes
**Agent**: Coordinator (Solo)

- [ ] **Step 1** [B] ~1m: Confirm location, branch, and clean tree.
  ```bash
  cd /Users/govan/tmp/projects/docdreamer/.claude/worktrees/adoring-noether-4a1b70 && git branch --show-current && git status --porcelain
  ```
- [ ] **Step 2** [V] ~30s: Branch is `claude/adoring-noether-4a1b70` and `git status --porcelain` prints nothing.
  - If dirty → stash or commit stray files before proceeding. If wrong branch → STOP.
- [ ] **Step 3** [B] ~1m: Confirm toolchain matches the pin.
  ```bash
  cat rust-toolchain.toml && rustc --version && cargo --version
  ```
- [ ] **Step 4** [B] ~3m: Baseline build.
  ```bash
  cargo build 2>&1 | tail -15
  ```
- [ ] **Step 5** [V] ~30s: Build succeeds (`Finished` line, zero errors).
  - If fail → this is a pre-existing breakage; STOP and report (do not start S3 on red).
- [ ] **Step 6** [B] ~3m: Full pre-commit gate (the project's own DoD gate).
  ```bash
  make check 2>&1 | tail -30
  ```
- [ ] **Step 7** [V] ~30s: **BASELINE GATE** — fmt-check clean, clippy clean at `-D warnings`, all tests pass (expect 14 unit + 2 integration green).
  - If fail → STOP. S3 must start from green.
- [ ] **Step 8** [B] ~1m: Record the pre-S3 test count and LOC for the CHANGELOG later.
  ```bash
  cargo test 2>&1 | grep -E 'test result' ; wc -l src/*.rs | tail -1
  ```
- [ ] **Step 9** [B] ~1m: Confirm winit / egui-winit versions back the pinch-gesture claim.
  ```bash
  grep -A1 -E '^name = "(winit|egui-winit)"' Cargo.lock | grep -E 'name|version'
  ```
- [ ] **Step 10** [V] ~30s: winit ≥ 0.30 and egui-winit = 0.34.x.
  - If winit < 0.30 → pinch path differs (old `TouchpadMagnify`); adjust Phase 4 accordingly.
- [ ] **Step 11** [R] ~2m: Re-read `src/app.rs` lines 112–233 (the `ui()` intent-collect → act → render → link-filter flow). This is the file every later phase edits.
- [ ] **Step 12** [C] ~1m: **PHASE 0 EXIT GATE + COMMIT** — baseline green, versions confirmed.
  ```bash
  git commit --allow-empty -m "[PLAN S3] Steps 1-12: green baseline verified (14u+2i tests, winit 0.30.13)"
  ```

---

## PHASE 1: muda SPIKE — PROVE ONE NATIVE MENU ITEM FIRES (Steps 13–32)

**Goal**: De-risk the entire sprint. Add `muda` as a macOS-only dep, build a *single* native top-of-screen menu with *one* working item ("Open…"), wire its event into eframe's update loop, and prove a click on the macOS menu bar triggers our action. Nothing else gets built until this gate is green.
**Prerequisite**: Phase 0 gate green.
**Time**: 60–90 minutes (highest-risk phase — eframe owns the winit loop; we must coexist with eframe's NSApplication).
**Agent**: Coordinator (needs iterative GUI verification on the Mac).

### Dependency + license gate

- [ ] **Step 13** [W] ~3m: Add `muda` as a **macOS-only** dependency so the Linux library/CI build never pulls GTK. In `Cargo.toml`, after the `[dependencies]` block, add a target-gated section:
  ```toml
  # Native macOS menu bar (NSMenu) via pure-Rust objc2 bindings — macOS only so
  # the Linux library build (CI) never pulls a GTK menu backend.
  [target.'cfg(target_os = "macos")'.dependencies]
  muda = "0.15"
  ```
- [ ] **Step 14** [B] ~2m: Resolve the new dep.
  ```bash
  cargo fetch 2>&1 | tail -5 && grep -A1 '^name = "muda"' Cargo.lock | head -4
  ```
- [ ] **Step 15** [V] ~30s: `muda` resolved (a version pinned in `Cargo.lock`).
  - If it failed to resolve → check crates.io for the current 0.x and pin it explicitly.
- [ ] **Step 16** [B] ~2m: **Barrister license gate** — the new dep must not introduce copyleft.
  ```bash
  cargo deny check licenses 2>&1 | tail -20 || echo "deny not installed: cargo install cargo-deny"
  ```
- [ ] **Step 17** [V] ~30s: `cargo deny` licenses pass (muda + its objc2 deps are MIT/Apache-2.0).
  - If a new license trips `deny.toml` → record it; do NOT silently allow copyleft. Escalate.
- [ ] **Step 18** [C] ~30s: **COMMIT** — dependency added and license-cleared.
  ```bash
  git add Cargo.toml Cargo.lock && git commit -m "[PLAN S3] Steps 13-18: add macOS-only muda dep, license gate green"
  ```

### Minimal native-menu scaffold

- [ ] **Step 19** [W] ~10m: Create `src/menu.rs` — a **macOS-only** module that builds the menu and is the single home for all native-menu code. For the spike, build just the App submenu + a File submenu with one custom "Open…" item. Sketch:
  ```rust
  //! Native macOS top-of-screen menu bar (NSMenu) via `muda`. macOS-only;
  //! on other targets this module is not compiled and the app is menu-less
  //! (keyboard shortcuts still work). All menu state lives here.
  #![cfg(target_os = "macos")]

  use muda::{Menu, Submenu, MenuItem, PredefinedMenuItem, accelerator::{Accelerator, Modifiers, Code}};

  /// String ids we match against in the eframe update loop.
  pub const ID_OPEN: &str = "file.open";

  /// Owns the menu so it isn't dropped (dropping tears down the NSMenu).
  pub struct MacMenu {
      _menu: Menu,
      pub open: MenuItem,
  }

  /// Build the menu and install it as the application main menu.
  pub fn build() -> MacMenu {
      let menu = Menu::new();

      // App menu (bold, app name): About + Quit are required for a sane macOS app.
      let app_m = Submenu::new("Doctor Dreamer", true);
      app_m.append_items(&[
          &PredefinedMenuItem::about(None, None),
          &PredefinedMenuItem::separator(),
          &PredefinedMenuItem::quit(None),
      ]).unwrap();

      // File menu with one real item for the spike.
      let open = MenuItem::with_id(ID_OPEN, "Open…", true,
          Some(Accelerator::new(Some(Modifiers::SUPER), Code::KeyO)));
      let file_m = Submenu::new("File", true);
      file_m.append(&open).unwrap();

      menu.append_items(&[&app_m, &file_m]).unwrap();
      menu.init_for_nsapp(); // sets NSApp.mainMenu — call after NSApp exists

      MacMenu { _menu: menu, open }
  }
  ```
  > NOTE: exact `muda` API names (`with_id`, `init_for_nsapp`, predefined constructors) are validated by this spike — adjust to the resolved 0.x if signatures differ. That is the whole point of Phase 1.
- [ ] **Step 20** [W] ~3m: Register the module. In `src/main.rs` add (above `mod app;`):
  ```rust
  #[cfg(target_os = "macos")]
  mod menu;
  ```
  and in `src/app.rs` add a macOS-only field to `DocDreamerApp`:
  ```rust
  #[cfg(target_os = "macos")]
  mac_menu: crate::menu::MacMenu,
  ```
  (Non-macOS builds omit the field entirely.)
- [ ] **Step 21** [W] ~5m: Build the menu in the creation path. eframe creates the `NSApplication` (via winit) **before** invoking the app-creator closure, so `DocDreamerApp::new(cc)` is a valid place to call `menu::build()`. Initialize the field there under `#[cfg(target_os = "macos")]`. Since `app.rs`'s `mod menu` lives in `main.rs`, reference it via `crate::menu` and make `menu` visible to `app` (declare `mod app;` after `mod menu;` and use `crate::menu`). If the module path fights the `bin` layout, move the `mod menu;` declaration so `app.rs` can see it (e.g. `#[path = "menu.rs"] #[cfg(target_os="macos")] mod menu;` inside `app.rs`).
- [ ] **Step 22** [B] ~3m: Compile the scaffold (don't run yet).
  ```bash
  cargo build 2>&1 | tail -25
  ```
- [ ] **Step 23** [V] ~1m: It compiles. Common failures: wrong `muda` item constructor signature; `init_for_nsapp` name; module visibility.
- [ ] **Step 24** [D] ~5m: If it fails to compile, open the resolved muda docs for the exact version:
  ```bash
  cargo doc -p muda --no-deps 2>&1 | tail -3 && find target/doc/muda -name 'index.html' | head -1
  ```
  Adjust constructor names/signatures to match. Two attempts max, then `[STUCK]`.
- [ ] **Step 25** [C] ~30s: **COMMIT** — scaffold compiles.
  ```bash
  git add -A && git commit -m "[PLAN S3] Steps 19-25: muda menu scaffold compiles (macOS-only module)"
  ```

### Wire the event into eframe's loop and prove it fires

- [ ] **Step 26** [W] ~8m: Poll menu events each frame. In `app.rs` `ui()`, near the top where intents are collected, add (macOS-only):
  ```rust
  #[cfg(target_os = "macos")]
  while let Ok(ev) = muda::MenuEvent::receiver().try_recv() {
      if ev.id() == &muda::MenuId::new(crate::menu::ID_OPEN) {
          want_open = true;
      }
  }
  ```
  `MenuEvent::receiver()` is a global channel, so no event-loop ownership is needed — this coexists with eframe.
- [ ] **Step 27** [B] ~3m: Run the app.
  ```bash
  cargo run 2>&1 | tail -20 &
  ```
- [ ] **Step 28** [V] ~3m: **SPIKE GATE (the make-or-break)** — observe ALL of:
  1. A **menu bar at the very top of the screen** shows **Doctor Dreamer** (bold) and **File**.
  2. The App menu contains **About Doctor Dreamer** and **Quit Doctor Dreamer** (⌘Q quits).
  3. **File ▸ Open…** is present with **⌘O** shown as its key-equivalent.
  4. Clicking **File ▸ Open…** (or pressing ⌘O) **opens the rfd file dialog** — proving the native event reached our app.
  - If all 4 pass → the native-menu architecture is validated; proceed.
  - If the menu does NOT appear or the click does nothing → Step 29.
- [ ] **Step 29** [D] ~8m: Debug branch (most-likely first):
  1. Menu absent → `init_for_nsapp()` ran before NSApp existed *or* eframe replaced the main menu after us. Try moving `menu::build()` to the **first frame** of `ui()` (guard with a `menu_built: bool`) instead of `new()`.
  2. Menu present, click dead → the `MenuId` comparison is wrong; print `ev.id()` and match the literal. Confirm `MenuEvent::receiver()` is polled every frame (it is, in `ui()`).
  3. App menu missing Quit → eframe's default menu was replaced; ensure our App submenu includes `PredefinedMenuItem::quit`.
  - Two full attempts. If still dead → `[STUCK]` Step 28, fall back to **in-window `egui::menu::bar`** (Decision #1) and re-scope Phase 5 to in-window. COMMIT the spike branch first.
- [ ] **Step 30** [B] ~30s: Stop the app (Quit from the menu, or):
  ```bash
  pkill -f 'target/debug/docdreamer' 2>/dev/null || true
  ```
- [ ] **Step 31** [B] ~2m: Regenerate third-party attributions now that a dep landed (so it never drifts).
  ```bash
  cargo bundle-licenses --format json --output THIRD_PARTY.json 2>&1 | tail -3 || echo "needs: cargo install cargo-bundle-licenses"
  ```
- [ ] **Step 32** [C] ~1m: **PHASE 1 EXIT GATE + COMMIT** — a real top-of-screen menu item triggers an in-app action; deps attributed.
  ```bash
  git add -A && git commit -m "[PLAN S3] Steps 26-32: SPIKE GREEN — native NSMenu item fires into eframe; THIRD_PARTY regen"
  ```
  - If pass → Phase 2. If `[STUCK]` → proceed on the in-window fallback and annotate every later "muda" step `[BLOCKED]`/substitute.

---

## PHASE 2: CONTINUOUS (SINGLE-PAGE SCROLL) VIEW — THE NEW DEFAULT (Steps 33–55)

**Goal**: Add a `ViewMode` (default **Continuous**) and render the whole front-matter-stripped body in one `ScrollArea`. Extract a tested `body_after_frontmatter()` so Continuous and Paged share one front-matter rule (Rams #6, "honest").
**Prerequisite**: Phase 1 gate green (or fallback chosen).
**Time**: 45 minutes
**Agent**: Coordinator; the `pagination.rs` work is delegatable [P].

### Testable core first (TDD red→green — the project's DoD)

- [ ] **Step 33** [W] ~5m **[P]**: In `src/pagination.rs`, add a failing-first unit test for a new public fn that returns the body with YAML front-matter removed but page breaks **untouched** (Continuous shows everything):
  ```rust
  #[test]
  fn body_after_frontmatter_strips_yaml_keeps_breaks() {
      let src = "---\ntitle: T\n---\n# Body\n\n---\n\nmore";
      let body = body_after_frontmatter(src);
      assert!(!body.contains("title:"), "raw YAML must be gone");
      assert!(body.contains("# Body") && body.contains("more"));
      assert!(body.contains("---"), "in-body thematic break is preserved in continuous view");
  }
  #[test]
  fn body_after_frontmatter_noop_without_frontmatter() {
      assert_eq!(body_after_frontmatter("# Hi\n\nx"), "# Hi\n\nx");
  }
  ```
- [ ] **Step 34** [B] ~1m **[P]**: Run — expect RED (fn doesn't exist).
  ```bash
  cargo test body_after_frontmatter 2>&1 | tail -15
  ```
- [ ] **Step 35** [V] ~30s: Tests fail to compile / fail (RED confirmed). Good.
- [ ] **Step 36** [W] ~6m **[P]**: Implement `body_after_frontmatter` in `pagination.rs`, reusing the existing `frontmatter_end()` so the rule lives in ONE place:
  ```rust
  /// The document body with any leading YAML front-matter removed, page breaks
  /// left intact. Used by the Continuous (single-scroll) view.
  pub fn body_after_frontmatter(source: &str) -> String {
      let all: Vec<&str> = source.lines().collect();
      let start = frontmatter_end(&all);
      all[start..].join("\n")
  }
  ```
- [ ] **Step 37** [B] ~1m **[P]**: Run — expect GREEN.
  ```bash
  cargo test body_after_frontmatter 2>&1 | tail -10
  ```
- [ ] **Step 38** [V] ~30s: Both new tests pass; no existing pagination test regressed.
  - If a regression appears → `frontmatter_end` was misused; revert to reading its index only.
- [ ] **Step 39** [C] ~1m: **COMMIT** — tested body extractor landed.
  ```bash
  git add src/pagination.rs && git commit -m "[PLAN S3] Steps 33-39: body_after_frontmatter() red→green (Continuous body source)"
  ```

### App state + rendering

- [ ] **Step 40** [W] ~4m: In `src/app.rs`, add the view-mode type and field. Above the struct:
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum ViewMode { Continuous, Paged }
  impl Default for ViewMode { fn default() -> Self { ViewMode::Continuous } } // S3: scroll-by-default
  ```
  Add `view_mode: ViewMode,` to `DocDreamerApp` and initialize `view_mode: ViewMode::Continuous,` in `new()`.
- [ ] **Step 41** [W] ~6m: Branch the CentralPanel render on `self.view_mode`. Replace the body render (currently always `self.pager.current_page()`) with:
  ```rust
  let body_src = match self.view_mode {
      ViewMode::Continuous =>
          std::borrow::Cow::Owned(docdreamer::pagination::body_after_frontmatter(&self.doc.source)),
      ViewMode::Paged => std::borrow::Cow::Borrowed(self.pager.current_page()),
  };
  egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
      CommonMarkViewer::new().show(ui, &mut self.md_cache, &body_src);
  });
  ```
  > Perf note: `body_after_frontmatter` allocates each frame. Acceptable for a reader (≤32 MiB, rendered once per repaint, egui only repaints on input). If profiling later flags it, cache the string on load. Do NOT pre-optimize now.
- [ ] **Step 42** [W] ~4m: Make the status line honest per mode. In the top `status` panel, show the page counter **only in Paged mode**:
  ```rust
  match self.view_mode {
      ViewMode::Paged => ui.label(format!("Page {}/{}", self.pager.current_index()+1, self.pager.page_count())),
      ViewMode::Continuous => ui.label("Continuous"),
  };
  ```
- [ ] **Step 43** [B] ~3m: Build + clippy.
  ```bash
  cargo build 2>&1 | tail -10 && cargo clippy --all-targets -- -D warnings 2>&1 | tail -10
  ```
- [ ] **Step 44** [V] ~30s: Clean build, zero clippy warnings.
  - If `Cow` import or borrow errors → ensure the `Cow` lives long enough (bind to a `let` before the closure, as written).
- [ ] **Step 45** [C] ~1m: **COMMIT** — Continuous render path in, gated by ViewMode.
  ```bash
  git add src/app.rs && git commit -m "[PLAN S3] Steps 40-45: ViewMode::Continuous default render path"
  ```
- [ ] **Step 46** [B] ~3m: Run and eyeball Continuous default with a multi-page test doc.
  ```bash
  printf '# One\n\nalpha\n\n---\n\n# Two\n\nbeta\n' > /tmp/s3demo.md && cargo run /tmp/s3demo.md 2>&1 | tail -5 &
  ```
- [ ] **Step 47** [V] ~2m: **CONTINUOUS GATE** — observe: the window shows **both** "One/alpha" **and** "Two/beta" in **one scrollable view** (the `---` renders as a rule, not a page cut); status line reads **"Continuous"**; the scrollbar appears when content overflows.
  - If only the first section shows → render is still pointing at `pager.current_page()`; fix Step 41.
- [ ] **Step 48** [B] ~30s: Stop the app.
  ```bash
  pkill -f 'target/debug/docdreamer' 2>/dev/null || true
  ```
- [ ] **Step 49** [B] ~2m: Confirm front-matter is still hidden in Continuous mode (security/UX parity).
  ```bash
  printf -- '---\ntitle: SECRET\n---\n# Visible\n' > /tmp/s3fm.md && cargo run /tmp/s3fm.md 2>&1 | tail -3 &
  ```
- [ ] **Step 50** [V] ~1m: Window shows **"Visible"** but **never** the raw `title: SECRET` line. Then stop the app (`pkill -f 'target/debug/docdreamer'`).
- [ ] **Step 51** [R] ~2m: Re-read the updated CentralPanel block to confirm the link-scheme filter (app.rs ~216) still runs after the render in both modes (it is mode-independent — good).
- [ ] **Step 52** [B] ~2m: Run the full unit suite (no regressions).
  ```bash
  cargo test 2>&1 | grep -E 'test result'
  ```
- [ ] **Step 53** [V] ~30s: All tests green (now 16 unit + 2 integration).
- [ ] **Step 54** [W] ~2m: Update the in-app `WELCOME` string: note "Continuous scroll by default — toggle Paged in the View menu."
- [ ] **Step 55** [C] ~1m: **PHASE 2 EXIT GATE + COMMIT** — Continuous is the verified default, front-matter still hidden, tests green.
  ```bash
  git add -A && git commit -m "[PLAN S3] Steps 46-55: Continuous default verified end-to-end; WELCOME updated"
  ```

---

## PHASE 3: PAGED MODE + ↑ FIRST / ↓ LAST (Steps 56–78)

**Goal**: Toggle between Continuous and Paged; in Paged mode bind **↑ → first page** and **↓ → final page** (plus keep existing ←/→ and PageUp/Down single-step). Plain ↑/↓ act on pages **only in Paged mode** so Continuous scrolling is untouched.
**Prerequisite**: Phase 2 gate green.
**Time**: 45 minutes
**Agent**: Coordinator; Paginator helpers delegatable [P].

### Paginator first/last (TDD)

- [ ] **Step 56** [W] ~4m **[P]**: Add red-first tests in `pagination.rs` for explicit first/last jumps:
  ```rust
  #[test]
  fn first_and_last_jumps() {
      let mut p = Paginator::new("a\n\n---\n\nb\n\n---\n\nc", DEFAULT_LINES_PER_PAGE);
      assert_eq!(p.page_count(), 3);
      p.last();  assert_eq!(p.current_index(), 2);
      p.first(); assert_eq!(p.current_index(), 0);
  }
  ```
- [ ] **Step 57** [B] ~1m **[P]**: Run — expect RED.
  ```bash
  cargo test first_and_last_jumps 2>&1 | tail -10
  ```
- [ ] **Step 58** [W] ~3m **[P]**: Implement on `Paginator` (thin wrappers over the existing `goto`):
  ```rust
  /// Jump to the first page.
  pub fn first(&mut self) { self.current = 0; }
  /// Jump to the final page.
  pub fn last(&mut self) { self.current = self.pages.len().saturating_sub(1); }
  ```
- [ ] **Step 59** [B] ~1m **[P]**: Run — expect GREEN.
  ```bash
  cargo test first_and_last_jumps 2>&1 | tail -8
  ```
- [ ] **Step 60** [V] ~30s: Green; no regression in `next_and_prev_respect_bounds` / `goto_clamps_into_range`.
- [ ] **Step 61** [C] ~1m: **COMMIT** — first/last landed red→green.
  ```bash
  git add src/pagination.rs && git commit -m "[PLAN S3] Steps 56-61: Paginator::first()/last() red→green"
  ```

### Wire the view-mode toggle + arrows

- [ ] **Step 62** [W] ~5m: In `app.rs` add intent flags and a toggle helper. New `want_*` bools: `want_view_toggle`, `want_first`, `want_last`. Add a method:
  ```rust
  fn set_paged(&mut self, paged: bool) {
      self.view_mode = if paged { ViewMode::Paged } else { ViewMode::Continuous };
  }
  ```
- [ ] **Step 63** [W] ~6m: In the `ctx.input(|i| …)` block, bind arrows **conditionally on mode**:
  ```rust
  // ←/→ and PageUp/PageDown single-step (Paged only).
  // ↑ → first page, ↓ → last page (Paged only); in Continuous they scroll.
  let paged = self.view_mode == ViewMode::Paged;
  if paged {
      if i.key_pressed(egui::Key::ArrowUp)   { want_first = true; }
      if i.key_pressed(egui::Key::ArrowDown) { want_last  = true; }
  }
  ```
  Keep the existing ←/→/PageUp/PageDown → next/prev bindings but guard them with `paged` too (in Continuous they should not consume arrows). NOTE: `self` is not borrowable inside the `ctx.input` closure — read `let paged = self.view_mode == ViewMode::Paged;` **before** the closure and capture the `bool`.
- [ ] **Step 64** [W] ~4m: In the "act on intents" section:
  ```rust
  if want_view_toggle { self.set_paged(self.view_mode == ViewMode::Continuous); }
  if want_first { self.pager.first(); }
  if want_last  { self.pager.last(); }
  ```
  Guard `want_next/prev` actions so they only fire in Paged mode.
- [ ] **Step 65** [B] ~3m: Build + clippy.
  ```bash
  cargo build 2>&1 | tail -8 && cargo clippy --all-targets -- -D warnings 2>&1 | tail -8
  ```
- [ ] **Step 66** [V] ~30s: Clean. If "cannot borrow `self`" in the input closure → you captured `self` instead of the pre-read `bool`; fix per Step 63 note.
- [ ] **Step 67** [C] ~1m: **COMMIT** — arrows + toggle wired (keyboard path).
  ```bash
  git add src/app.rs && git commit -m "[PLAN S3] Steps 62-67: Paged ↑=first ↓=last, ←/→ step, mode-guarded arrows"
  ```

### Temporary keyboard toggle to test before the menu exists

- [ ] **Step 68** [W] ~2m: Add a **temporary** dev toggle so Paged is reachable before Phase 5 builds the menu: bind `⌘P` → `want_view_toggle` (will ALSO be the View-menu item later; the intent-bool merge makes double-sourcing harmless).
- [ ] **Step 69** [B] ~3m: Run with a 3-section doc.
  ```bash
  printf '# A\n\n---\n\n# B\n\n---\n\n# C\n' > /tmp/s3pages.md && cargo run /tmp/s3pages.md 2>&1 | tail -5 &
  ```
- [ ] **Step 70** [V] ~3m: **PAGED GATE** — press **⌘P**: status flips to **"Page 1/3"**, only "A" shows. Press **↓**: jumps to **"Page 3/3"** ("C"). Press **↑**: back to **"Page 1/3"** ("A"). Press **→**: "Page 2/3". Press **⌘P** again: back to **Continuous** (all three sections scroll).
  - If ↑/↓ scroll instead of jumping while Paged → the `paged` guard captured wrong; re-check Step 63.
  - If ↑/↓ jump pages while Continuous → guard missing on the Continuous branch.
- [ ] **Step 71** [B] ~30s: Stop the app.
  ```bash
  pkill -f 'target/debug/docdreamer' 2>/dev/null || true
  ```
- [ ] **Step 72** [V] ~1m: Re-confirm Continuous scrolling still works (↑/↓ scroll, no page jump) by re-running `/tmp/s3demo.md` briefly, then stop the app.
- [ ] **Step 73** [W] ~2m: Update `WELCOME`: document ⌘P (toggle view), and "↑ first page / ↓ last page (Paged)".
- [ ] **Step 74** [B] ~2m: Full test suite.
  ```bash
  cargo test 2>&1 | grep -E 'test result'
  ```
- [ ] **Step 75** [V] ~30s: All green (17 unit + 2 integration).
- [ ] **Step 76** [B] ~2m: fmt + clippy gate.
  ```bash
  cargo fmt -- --check && cargo clippy --all-targets -- -D warnings 2>&1 | tail -6
  ```
- [ ] **Step 77** [V] ~30s: fmt clean, clippy clean.
- [ ] **Step 78** [C] ~1m: **PHASE 3 EXIT GATE + COMMIT** — Paged mode + ↑/↓ first/last verified; Continuous untouched.
  ```bash
  git add -A && git commit -m "[PLAN S3] Steps 68-78: Paged mode verified (↑first ↓last, ⌘P toggle); WELCOME updated"
  ```

---

## PHASE 4: FONT ZOOM — KEYBOARD + TRACKPAD PINCH (Steps 79–100)

**Goal**: Unify zoom clamping behind one tested helper, keep ⌘+/⌘−/⌘0, and add **trackpad pinch-to-zoom** by reading `i.zoom_delta()`. This is the direct answer to "what do we need for touchpad finger zoom?" — **pure Rust**, no Swift: winit 0.30 delivers the macOS magnify gesture and egui-winit 0.34 maps it to `Event::Zoom`, surfaced as `InputState::zoom_delta()`.
**Prerequisite**: Phase 3 gate green.
**Time**: 30 minutes
**Agent**: Coordinator.

### Clamp helper (TDD — pure f32, runs under `cargo test`)

- [ ] **Step 79** [W] ~4m: In `src/app.rs`, replace the inline zoom clamps with one helper + tests:
  ```rust
  /// Clamp a proposed zoom factor into the supported range.
  fn clamp_zoom(z: f32) -> f32 { z.clamp(ZOOM_MIN, ZOOM_MAX) }

  #[cfg(test)]
  mod tests {
      use super::*;
      #[test] fn zoom_clamps_low()  { assert_eq!(clamp_zoom(0.1), ZOOM_MIN); }
      #[test] fn zoom_clamps_high() { assert_eq!(clamp_zoom(9.9), ZOOM_MAX); }
      #[test] fn zoom_passes_mid()  { assert_eq!(clamp_zoom(1.0), 1.0); }
      #[test] fn view_mode_default_is_continuous() { assert_eq!(ViewMode::default(), ViewMode::Continuous); }
  }
  ```
- [ ] **Step 80** [B] ~1m: Run — these compile/pass immediately (helper added in same step).
  ```bash
  cargo test --bin docdreamer 2>&1 | grep -E 'test result|zoom|view_mode'
  ```
- [ ] **Step 81** [V] ~30s: 4 new bin-tests pass.
  - If `cargo test --bin` finds no tests → confirm `#[cfg(test)] mod tests` is inside `app.rs` and `app` is reachable from `main.rs`.
- [ ] **Step 82** [W] ~3m: Route the existing keyboard zoom through the helper. Replace the three inline clamps:
  ```rust
  if want_zoom_in    { self.zoom = clamp_zoom(self.zoom * ZOOM_STEP); ctx.set_zoom_factor(self.zoom); }
  if want_zoom_out   { self.zoom = clamp_zoom(self.zoom / ZOOM_STEP); ctx.set_zoom_factor(self.zoom); }
  if want_zoom_reset { self.zoom = 1.0;                                ctx.set_zoom_factor(self.zoom); }
  ```
- [ ] **Step 83** [C] ~1m: **COMMIT** — clamp helper + tests.
  ```bash
  git add src/app.rs && git commit -m "[PLAN S3] Steps 79-83: clamp_zoom() helper + bin tests (zoom + view-mode default)"
  ```

### Trackpad pinch

- [ ] **Step 84** [W] ~5m: Read the pinch gesture inside the **existing** `ctx.input(|i| { … })` closure (one borrow), storing a local factor; act on it after the closure:
  ```rust
  // inside ctx.input(|i| { ... }):
  pinch = i.zoom_delta();           // 1.0 = no gesture; >1 = fingers apart (zoom in)
  ```
  Declare `let mut pinch = 1.0_f32;` before the closure. Then in the act section:
  ```rust
  if (pinch - 1.0).abs() > f32::EPSILON {
      self.zoom = clamp_zoom(self.zoom * pinch);
      ctx.set_zoom_factor(self.zoom);
  }
  ```
- [ ] **Step 85** [B] ~3m: Build + clippy.
  ```bash
  cargo build 2>&1 | tail -8 && cargo clippy --all-targets -- -D warnings 2>&1 | tail -6
  ```
- [ ] **Step 86** [V] ~30s: Clean build, no warnings.
- [ ] **Step 87** [B] ~2m: Run for the gesture test.
  ```bash
  cargo run /tmp/s3demo.md 2>&1 | tail -5 &
  ```
- [ ] **Step 88** [V] ~3m: **PINCH GATE** — on the trackpad, **pinch out** (two fingers apart) → text/UI **grows**; **pinch in** → **shrinks**; it **stops** at the 0.5×/4.0× clamps and does not runaway. ⌘+/⌘−/⌘0 still work and share the same clamp.
  - If pinch does nothing → Step 89.
  - If pinch zooms **twice as fast** / feels doubled → egui is *also* applying the delta; switch to reading raw `Event::Zoom` only, or set the factor via `ctx.options_mut(|o| o.zoom_factor = self.zoom)` once instead of `set_zoom_factor`. (Pick one application site.)
- [ ] **Step 89** [D] ~5m: If pinch is dead: confirm the gesture reaches egui at all —
  ```bash
  # Temporarily log near the input closure: eprintln!("zoom_delta={}", i.zoom_delta());
  cargo run /tmp/s3demo.md 2>&1 | grep -m5 zoom_delta
  ```
  If it stays `1` while you pinch → the OS gesture isn't arriving (System Settings ▸ Trackpad ▸ "Smart zoom"/"Zoom in or out" must be enabled; some Macs disable it). If it changes but the UI doesn't → you're not calling `set_zoom_factor`. Remove the temp log after. Two attempts → `[STUCK]` (keyboard zoom still ships).
- [ ] **Step 90** [B] ~30s: Stop the app.
  ```bash
  pkill -f 'target/debug/docdreamer' 2>/dev/null || true
  ```
- [ ] **Step 91** [W] ~2m: Update `WELCOME`: add "**Pinch** the trackpad to zoom" to the controls list.
- [ ] **Step 92** [B] ~2m: Full test suite + fmt.
  ```bash
  cargo test 2>&1 | grep -E 'test result' && cargo fmt -- --check && echo FMT_OK
  ```
- [ ] **Step 93** [V] ~30s: All green (≈21 unit/bin + 2 integration), fmt clean.
- [ ] **Step 94** [C] ~1m: **PHASE 4 EXIT GATE + COMMIT** — pinch + keyboard zoom share one clamp; verified on trackpad.
  ```bash
  git add -A && git commit -m "[PLAN S3] Steps 84-94: trackpad pinch-to-zoom (zoom_delta) verified; WELCOME updated"
  ```

> **Steps 95–100 reserved** (buffer for pinch debug overflow / sensitivity tuning). If unused, skip straight to Phase 5. If you tuned a pinch sensitivity factor (e.g. damping `pinch` toward 1.0), record the chosen constant here and commit.

- [ ] **Step 95–100** [P]: *(reserved buffer — no-op if Phase 4 passed first try)*

---

## PHASE 5: BUILD THE SEVEN NATIVE MENUS (Steps 101–140)

**Goal**: Grow the Phase-1 spike scaffold into the full **App / File / Edit / Format / View / Window / Help** bar with correct accelerators, a checkable View-mode pair, and enable/disable of the page-jump items by mode. Wire every custom item id into the `app.rs` intent merge. Predefined items (Quit, About, Copy, Select All, Close, Minimize) self-perform; we only handle custom ids.
**Prerequisite**: Phases 1–4 green. (If Phase 1 went `[STUCK]` → fallback: build the same structure with `egui::menu::bar` *inside* the window; all id-wiring below maps 1:1 to egui menu button click handlers.)
**Time**: 90 minutes
**Agent**: Coordinator (GUI iteration).

### Declare ids + expand the builder

- [ ] **Step 101** [W] ~4m: In `src/menu.rs`, declare all custom item ids as `pub const`:
  ```rust
  pub const ID_OPEN: &str = "file.open";
  pub const ID_FONT_INC: &str = "format.font.inc";
  pub const ID_FONT_DEC: &str = "format.font.dec";
  pub const ID_FONT_RESET: &str = "format.font.reset";
  pub const ID_VIEW_CONTINUOUS: &str = "view.continuous";
  pub const ID_VIEW_PAGED: &str = "view.paged";
  pub const ID_FIRST_PAGE: &str = "view.first";
  pub const ID_LAST_PAGE: &str = "view.last";
  pub const ID_FULLSCREEN: &str = "view.fullscreen";
  pub const ID_HELP: &str = "help.controls";
  ```
- [ ] **Step 102** [W] ~5m: Extend `MacMenu` to hold the handles we mutate at runtime (check state + enabled state):
  ```rust
  pub struct MacMenu {
      _menu: Menu,
      continuous: muda::CheckMenuItem,
      paged: muda::CheckMenuItem,
      first: MenuItem,
      last: MenuItem,
  }
  impl MacMenu {
      /// Reflect current view mode into the menu each frame (cheap).
      pub fn sync(&self, paged: bool) {
          self.continuous.set_checked(!paged);
          self.paged.set_checked(paged);
          self.first.set_enabled(paged);   // page jumps only meaningful when paged
          self.last.set_enabled(paged);
      }
  }
  ```
- [ ] **Step 103** [W] ~4m: **App menu** (bold) with version-bearing About (satisfies Decision #2) + standard items:
  ```rust
  let about_md = muda::AboutMetadata {
      name: Some("Doctor Dreamer's Mark Down Reader".into()),
      version: Some(env!("CARGO_PKG_VERSION").into()),
      copyright: Some("© 2026 bellistech".into()),
      ..Default::default()
  };
  let app_m = Submenu::new("Doctor Dreamer", true);
  app_m.append_items(&[
      &PredefinedMenuItem::about(Some("About Doctor Dreamer"), Some(about_md)),
      &PredefinedMenuItem::separator(),
      &PredefinedMenuItem::hide(None),
      &PredefinedMenuItem::hide_others(None),
      &PredefinedMenuItem::separator(),
      &PredefinedMenuItem::quit(None),
  ]).unwrap();
  ```
- [ ] **Step 104** [W] ~4m: **File menu** — Open (⌘O), separator, Close Window (⌘W):
  ```rust
  let open = MenuItem::with_id(ID_OPEN, "Open…", true,
      Some(Accelerator::new(Some(Modifiers::SUPER), Code::KeyO)));
  let file_m = Submenu::new("File", true);
  file_m.append_items(&[&open, &PredefinedMenuItem::separator(),
      &PredefinedMenuItem::close_window(None)]).unwrap();
  ```
- [ ] **Step 105** [C] ~30s: **COMMIT** — ids + App/File menus.
  ```bash
  git add src/menu.rs && git commit -m "[PLAN S3] Steps 101-105: menu ids + App/File submenus with version About"
  ```
- [ ] **Step 106** [W] ~4m: **Edit menu** — best-effort Copy + Select All (predefined; act on focused selectable text):
  ```rust
  let edit_m = Submenu::new("Edit", true);
  edit_m.append_items(&[&PredefinedMenuItem::copy(None),
      &PredefinedMenuItem::select_all(None)]).unwrap();
  ```
- [ ] **Step 107** [W] ~5m: **Format menu** — the font-size trio with mac key-equivalents:
  ```rust
  let inc = MenuItem::with_id(ID_FONT_INC, "Increase Font Size", true,
      Some(Accelerator::new(Some(Modifiers::SUPER), Code::Equal)));
  let dec = MenuItem::with_id(ID_FONT_DEC, "Decrease Font Size", true,
      Some(Accelerator::new(Some(Modifiers::SUPER), Code::Minus)));
  let reset = MenuItem::with_id(ID_FONT_RESET, "Actual Size", true,
      Some(Accelerator::new(Some(Modifiers::SUPER), Code::Digit0)));
  let format_m = Submenu::new("Format", true);
  format_m.append_items(&[&inc, &dec, &reset]).unwrap();
  ```
- [ ] **Step 108** [W] ~6m: **View menu** — checkable Continuous/Paged pair, first/last (⌘↑/⌘↓), full screen (⌃⌘F):
  ```rust
  let continuous = muda::CheckMenuItem::with_id(ID_VIEW_CONTINUOUS, "Continuous", true, true, None);
  let paged      = muda::CheckMenuItem::with_id(ID_VIEW_PAGED, "Paged", true, false, None);
  let first = MenuItem::with_id(ID_FIRST_PAGE, "Go to First Page", false,
      Some(Accelerator::new(Some(Modifiers::SUPER), Code::ArrowUp)));
  let last  = MenuItem::with_id(ID_LAST_PAGE, "Go to Last Page", false,
      Some(Accelerator::new(Some(Modifiers::SUPER), Code::ArrowDown)));
  let full = MenuItem::with_id(ID_FULLSCREEN, "Enter Full Screen", true,
      Some(Accelerator::new(Some(Modifiers::SUPER | Modifiers::CONTROL), Code::KeyF)));
  let view_m = Submenu::new("View", true);
  view_m.append_items(&[&continuous, &paged, &PredefinedMenuItem::separator(),
      &first, &last, &PredefinedMenuItem::separator(), &full]).unwrap();
  ```
- [ ] **Step 109** [W] ~3m: **Window menu** — predefined Minimize (⌘M) + Zoom:
  ```rust
  let window_m = Submenu::new("Window", true);
  window_m.append_items(&[&PredefinedMenuItem::minimize(None),
      &PredefinedMenuItem::maximize(None)]).unwrap();
  ```
  > If `maximize` isn't in this muda version, drop it — Minimize alone is acceptable; note in commit.
- [ ] **Step 110** [W] ~3m: **Help menu** — controls/welcome:
  ```rust
  let help_item = MenuItem::with_id(ID_HELP, "Doctor Dreamer Help", true, None);
  let help_m = Submenu::new("Help", true);
  help_m.append(&help_item).unwrap();
  ```
- [ ] **Step 111** [W] ~4m: Assemble in macOS menu-bar order and install; return populated `MacMenu`:
  ```rust
  menu.append_items(&[&app_m, &file_m, &edit_m, &format_m, &view_m, &window_m, &help_m]).unwrap();
  menu.init_for_nsapp();
  MacMenu { _menu: menu, continuous, paged, first, last }
  ```
- [ ] **Step 112** [B] ~3m: Build.
  ```bash
  cargo build 2>&1 | tail -20
  ```
- [ ] **Step 113** [V] ~1m: Compiles. Failures are almost always exact muda constructor/enum names — adjust to the resolved version (see Step 24 doc path).
- [ ] **Step 114** [C] ~1m: **COMMIT** — full seven-menu builder compiles.
  ```bash
  git add src/menu.rs && git commit -m "[PLAN S3] Steps 106-114: full App/File/Edit/Format/View/Window/Help builder"
  ```

### Wire every id into the app intent merge

- [ ] **Step 115** [W] ~8m: In `app.rs`, expand the macOS MenuEvent poll to map all custom ids to the existing intent bools (predefined items self-perform, so they're absent here):
  ```rust
  #[cfg(target_os = "macos")]
  while let Ok(ev) = muda::MenuEvent::receiver().try_recv() {
      match ev.id().0.as_str() {
          crate::menu::ID_OPEN        => want_open = true,
          crate::menu::ID_FONT_INC    => want_zoom_in = true,
          crate::menu::ID_FONT_DEC    => want_zoom_out = true,
          crate::menu::ID_FONT_RESET  => want_zoom_reset = true,
          crate::menu::ID_VIEW_CONTINUOUS => self.set_paged(false),
          crate::menu::ID_VIEW_PAGED      => self.set_paged(true),
          crate::menu::ID_FIRST_PAGE  => want_first = true,
          crate::menu::ID_LAST_PAGE   => want_last  = true,
          crate::menu::ID_FULLSCREEN  => want_fullscreen = true,
          crate::menu::ID_HELP        => self.load(docdreamer::document::Document::from_text(WELCOME)),
          _ => {}
      }
  }
  ```
  > The intent-bool merge means a menu click and its key-equivalent collapse to one action per frame — no double-fire.
- [ ] **Step 116** [W] ~3m: Sync menu state to view mode once per frame (after acting on intents), macOS-only:
  ```rust
  #[cfg(target_os = "macos")]
  self.mac_menu.sync(self.view_mode == ViewMode::Paged);
  ```
- [ ] **Step 117** [W] ~2m: Remove the **temporary** ⌘P dev toggle from Step 68 (the View menu now owns mode switching; ⌘P collides with the macOS Print convention).
- [ ] **Step 118** [B] ~3m: Build + clippy.
  ```bash
  cargo build 2>&1 | tail -8 && cargo clippy --all-targets -- -D warnings 2>&1 | tail -8
  ```
- [ ] **Step 119** [V] ~30s: Clean build, zero warnings.
  - If "no field `mac_menu`" on non-macOS → the poll/sync blocks must be `#[cfg(target_os = "macos")]` (they are); ensure the field is too.
- [ ] **Step 120** [C] ~1m: **COMMIT** — all menu ids wired; temp toggle removed.
  ```bash
  git add src/app.rs && git commit -m "[PLAN S3] Steps 115-120: wire menu ids→intents, per-frame menu sync, drop temp ⌘P"
  ```

### Verify each menu live

- [ ] **Step 121** [B] ~2m: Run with the 3-page doc.
  ```bash
  cargo run /tmp/s3pages.md 2>&1 | tail -5 &
  ```
- [ ] **Step 122** [V] ~1m: **App menu** — "Doctor Dreamer" bold; "About Doctor Dreamer" shows name + **version 0.2.0**; ⌘Q quits.
- [ ] **Step 123** [V] ~1m: **File ▸ Open…** (⌘O) opens the rfd dialog; **Close Window** (⌘W) closes/hides.
- [ ] **Step 124** [V] ~1m: **Edit ▸ Copy / Select All** appear (best-effort; may be inert on non-selectable text — acceptable).
- [ ] **Step 125** [V] ~1m: **Format ▸ Increase / Decrease / Actual Size** (⌘= / ⌘− / ⌘0) zoom the text and reset it.
- [ ] **Step 126** [V] ~2m: **View ▸ Continuous/Paged** — clicking **Paged** check-marks it, unchecks Continuous, status → "Page 1/3", and **Go to First/Last Page become enabled**; **⌘↓** jumps to 3/3, **⌘↑** to 1/3; clicking **Continuous** re-checks it and **greys out** First/Last.
- [ ] **Step 127** [V] ~1m: **View ▸ Enter Full Screen** (⌃⌘F) toggles full screen (same as F11).
- [ ] **Step 128** [V] ~1m: **Window ▸ Minimize** (⌘M) minimizes; **Zoom** zooms the window (if present).
- [ ] **Step 129** [V] ~2m: **Help ▸ Doctor Dreamer Help** loads the WELCOME/controls page into the view.
- [ ] **Step 130** [V] ~1m: **MENU MATRIX GATE** — every item above behaved as described. List any dead/incorrect item.
  - If any custom item is dead → its `ID_*` match arm or accelerator `Code` is wrong; fix and re-run. Predefined dead → wrong predefined constructor.
- [ ] **Step 131** [D] ~5m: For any dead custom item, print the received id to confirm the literal:
  ```bash
  # temporarily: eprintln!("menu id = {:?}", ev.id());
  cargo run /tmp/s3pages.md 2>&1 | grep -m10 'menu id'
  ```
  Match the printed string exactly; remove the temp log. Two attempts → `[STUCK]` that item, keep the rest.
- [ ] **Step 132** [B] ~30s: Stop the app.
  ```bash
  pkill -f 'target/debug/docdreamer' 2>/dev/null || true
  ```
- [ ] **Step 133** [C] ~1m: **COMMIT** — menu matrix verified.
  ```bash
  git add -A && git commit -m "[PLAN S3] Steps 121-133: live menu matrix verified (7 menus, accelerators, view sync)"
  ```
- [ ] **Step 134** [W] ~4m **[P]**: *(stretch)* **File ▸ Open Recent** — a submenu with one entry (the persisted last path from `cc.storage`). Build it in `menu::build` from an optional `last_path: Option<String>` arg; id `"file.recent.0"` → `open_path(last)`. Skip if it complicates `build()`'s signature — note as deferred.
- [ ] **Step 135** [B] ~2m: If Step 134 done, build + run; verify Open Recent reopens the last file. Else no-op.
- [ ] **Step 136** [V] ~30s: Open Recent works, or explicitly deferred (recorded in commit).
- [ ] **Step 137** [C] ~1m: **COMMIT** — Open Recent (or deferral note).
  ```bash
  git add -A && git commit -m "[PLAN S3] Steps 134-137: File▸Open Recent (or deferred)"
  ```
- [ ] **Step 138** [W] ~3m: *(optional, Decision #2)* If Muck wants a **literal standalone "About" top-level menu** in addition to the App-menu About, add `let about_m = Submenu::new("About", true); about_m.append(&PredefinedMenuItem::about(...))` and append it last. Default: **skip** (App-menu About is idiomatic).
- [ ] **Step 139** [B] ~2m: fmt + clippy + tests gate.
  ```bash
  cargo fmt -- --check && cargo clippy --all-targets -- -D warnings 2>&1 | tail -6 && cargo test 2>&1 | grep 'test result'
  ```
- [ ] **Step 140** [V] ~30s: **PHASE 5 EXIT GATE** — fmt clean, clippy clean, all tests green, seven menus live and wired.
  ```bash
  git add -A && git commit -m "[PLAN S3] Steps 138-140: PHASE 5 gate — seven native menus complete, gates green"
  ```

---

## PHASE 6: INTEGRATION & END-TO-END VERIFICATION (Steps 141–158)

**Goal**: Prove all three features coexist (menu + view modes + zoom/pinch), the security spine is intact, and the cross-platform library build still compiles without muda.
**Prerequisite**: Phase 5 gate green.
**Time**: 45 minutes
**Agent**: Coordinator.

- [ ] **Step 141** [B] ~3m: Full project gate.
  ```bash
  make check 2>&1 | tail -25
  ```
- [ ] **Step 142** [V] ~30s: fmt + clippy(`-D warnings`) + tests all pass.
- [ ] **Step 143** [B] ~2m: **Security: link allow-list still fires** after the render changes. Run with a hostile-scheme doc.
  ```bash
  printf '# X\n\n[click](javascript:alert(1)) and [ok](https://example.com)\n' > /tmp/s3evil.md && cargo run /tmp/s3evil.md 2>&1 | tail -3 &
  ```
- [ ] **Step 144** [V] ~2m: Clicking the `javascript:` link shows the red "Blocked link" error and does **not** open anything; `https:` is allowed. (Confirms the `OutputCommand::OpenUrl` filter survived Phase 2's CentralPanel edits.) Stop the app afterward.
- [ ] **Step 145** [B] ~2m: **Security: front-matter hidden in BOTH modes.** Load `/tmp/s3fm.md`, toggle Continuous↔Paged via the View menu.
  ```bash
  cargo run /tmp/s3fm.md 2>&1 | tail -3 &
  ```
- [ ] **Step 146** [V] ~2m: `title: SECRET` never appears in Continuous or Paged. Stop the app.
- [ ] **Step 147** [B] ~3m: **Cross-platform guard** — the library must still build GUI-free without muda (proves the macOS gating is correct). Build just the lib target:
  ```bash
  cargo build --lib 2>&1 | tail -8
  ```
- [ ] **Step 148** [V] ~30s: `--lib` builds (it never references `menu`/muda). If it pulls muda → a `#[cfg]` leaked; the menu module must be bin-only + target-gated.
- [ ] **Step 149** [B] ~3m: **Supply-chain re-scan** after the new dep.
  ```bash
  cargo audit 2>&1 | tail -15 ; cargo deny check 2>&1 | tail -15
  ```
- [ ] **Step 150** [V] ~30s: **SECURITY GATE** — 0 vulnerabilities, deny (licenses/bans/sources/advisories) clean.
  - If a new advisory hits muda/objc2 → record it; pin/patch or `[STUCK]` with the advisory id.
- [ ] **Step 151** [C] ~1m: **COMMIT** — integration + security gates green.
  ```bash
  git add -A && git commit -m "[PLAN S3] Steps 141-151: integration + security gates green (links, front-matter, lib build, audit/deny)"
  ```
- [ ] **Step 152** [B] ~4m: **Release build** sanity (size profile + LTO unaffected by the new dep).
  ```bash
  cargo build --release 2>&1 | tail -6 && ls -lh target/release/docdreamer
  ```
- [ ] **Step 153** [V] ~1m: Release binary builds; size still reasonable (~4–6 MB; muda adds little). Record the size for the CHANGELOG.
- [ ] **Step 154** [B] ~3m: **Bundle smoke** (the marquee use case — a real `.app` with a real menu bar).
  ```bash
  cargo bundle --release 2>&1 | tail -8 || echo "needs: cargo install cargo-bundle"
  ```
- [ ] **Step 155** [V] ~2m: `.app` builds; launching it shows the top-of-screen menu bar (bundle id `tech.bellis.docdreamer`).
- [ ] **Step 156** [B] ~2m: Clean up scratch files.
  ```bash
  rm -f /tmp/s3demo.md /tmp/s3fm.md /tmp/s3pages.md /tmp/s3evil.md
  ```
- [ ] **Step 157** [B] ~1m: Final test count for the CHANGELOG.
  ```bash
  cargo test 2>&1 | grep -E 'test result'
  ```
- [ ] **Step 158** [C] ~1m: **PHASE 6 EXIT GATE + COMMIT** — all features integrated, security intact, release + bundle build.
  ```bash
  git add -A && git commit -m "[PLAN S3] Steps 152-158: release + .app bundle build with native menu; scratch cleaned"
  ```

---

## PHASE 7: DOCS, VERSION BUMP & SHIP v0.3.0 (Steps 159–178)

**Goal**: Ripple every doc layer in lockstep (Librarian), bump to v0.3.0, regenerate attributions, check the battle plan, and ship.
**Prerequisite**: Phase 6 gate green.
**Time**: 45 minutes
**Agent**: Coordinator; doc edits delegatable [P].

- [ ] **Step 159** [W] ~6m **[P]**: **README.md** — this is the biggest doc shift. Update the opening ("No menus" is no longer literally true): reframe to "A native menu bar exposing a tiny, fixed set of controls." Update the **Controls** table to add: menu bar, View ▸ Continuous/Paged, ↑ first / ↓ last (Paged), pinch-to-zoom. Update **Pagination** to note Continuous is the default and Paged is opt-in. Update **Layout** to list `src/menu.rs`.
- [ ] **Step 160** [W] ~3m **[P]**: **README Design section** — address the Rams tension head-on (honest, #6): a native menu bar *increases discoverability* of existing functions at zero window-chrome cost; the reader still does one job.
- [ ] **Step 161** [W] ~4m **[P]**: **CHANGELOG.md** — add a `v0.3.0` entry: native macOS menu bar (7 menus via muda), Continuous default + opt-in Paged (↑first/↓last), trackpad pinch-to-zoom; note the macOS-only `muda` dep and the unchanged security posture; record binary size + test count.
- [ ] **Step 162** [W] ~4m **[P]**: **docs/threat-register.md** — add a supply-chain entry for `muda`/objc2 (new dep, macOS-only, attributed in THIRD_PARTY.json, no new untrusted-input path — menus act on already-sanitized state). Confirm DD link-allow-list + bidi/C0 strip entries remain accurate post-refactor.
- [ ] **Step 163** [W] ~2m: **Cargo.toml** — bump `version = "0.3.0"` (package **and** `[package.metadata.bundle]` version) and refresh `long_description` to mention the menu bar + view modes.
- [ ] **Step 164** [B] ~2m: Regenerate third-party attributions against the final lockfile.
  ```bash
  cargo bundle-licenses --format json --output THIRD_PARTY.json 2>&1 | tail -3
  ```
- [ ] **Step 165** [V] ~30s: `THIRD_PARTY.json` includes `muda` (+ its objc2 deps). Apache-2.0 §4 / MIT notices satisfied.
- [ ] **Step 166** [C] ~1m: **COMMIT** — docs + version + attributions.
  ```bash
  git add -A && git commit -m "[PLAN S3] Steps 159-166: docs ripple (README/CHANGELOG/threat-register), v0.3.0 bump, THIRD_PARTY regen"
  ```
- [ ] **Step 167** [W] ~5m: **Check off this battle plan** — mark every completed step `[x]`, append a `### Verification` block (what was proven live: menu matrix, pinch gesture, mode toggle, security gates), and note any `[STUCK]`/deferred items (e.g. Open Recent, standalone About).
- [ ] **Step 168** [B] ~3m: **Final full gate.**
  ```bash
  make check 2>&1 | tail -20
  ```
- [ ] **Step 169** [V] ~30s: **SHIP GATE** — fmt + clippy(`-D warnings`) + all tests green.
  - If anything is red → do NOT tag. Fix or `[STUCK]`.
- [ ] **Step 170** [B] ~1m: Confirm the tree is fully committed.
  ```bash
  git status --porcelain
  ```
- [ ] **Step 171** [V] ~30s: Working tree clean.
- [ ] **Step 172** [C] ~1m: **COMMIT** — battle plan checked off.
  ```bash
  git add -A && git commit -m "[PLAN S3] Steps 167-172: battle-plan-s3 checked off, verification recorded — v0.3.0 ready"
  ```
- [ ] **Step 173** [B] ~1m: *(if releasing now)* Tag v0.3.0.
  ```bash
  git tag -a v0.3.0 -m "docdreamer v0.3.0 — native menu bar, continuous/paged view, pinch-zoom"
  ```
- [ ] **Step 174** [V] ~30s: Tag created (`git tag | grep v0.3.0`). *(Muck decides whether to push.)*
- [ ] **Step 175** [B] ~2m: Summarize the diff for the merge/PR description.
  ```bash
  git log --oneline main..HEAD | head -40 && git diff --stat main..HEAD | tail -20
  ```
- [ ] **Step 176** [V] ~1m: Diff is the expected set (src/menu.rs new; app.rs, pagination.rs, Cargo.toml, README, CHANGELOG, threat-register, THIRD_PARTY changed).
- [ ] **Step 177** [R] ~2m: Re-read README controls + CHANGELOG once more for honesty (no stale "No menus" wording, version consistent everywhere).
- [ ] **Step 178** [V] ~1m: **PHASE 7 EXIT GATE / SHIP** — docs honest, v0.3.0 consistent across Cargo.toml/bundle/CHANGELOG/tag, plan checked off. **S3 complete.**

---

## APPENDIX A: EMERGENCY PROCEDURES

### A1 — Native menu bar never appears
1. The single most common cause: `init_for_nsapp()` ran before the `NSApplication` existed. Move `menu::build()` out of `App::new` and into the **first frame** of `ui()`, guarded by a `menu_built: bool` flag.
2. Menu appears for a flash then vanishes → eframe replaced `NSApp.mainMenu` after you. Rebuild on first frame (as above), which runs after eframe finishes init.
3. Still nothing → confirm you're running the **bundled `.app`** or a foreground binary; a backgrounded process won't own the menu bar. Bring the window to front (click it).
4. Last resort → fall back to in-window `egui::menu::bar` (Decision #1); the id→intent wiring is reused verbatim.

### A2 — A menu item is dead (custom item, no action)
1. Print the received id: temporarily `eprintln!("{:?}", ev.id());` in the poll loop; click the item; match the exact literal against your `ID_*` const.
2. Accelerator fires but click doesn't (or vice-versa) → both route to the same `want_*` bool; verify the `match` arm exists and isn't shadowed by an earlier `_ => {}`.
3. Predefined item dead → wrong constructor for this muda version; check `cargo doc -p muda`.

### A3 — Double zoom / runaway pinch
Symptom: one pinch zooms twice as far as expected. Cause: egui is *also* applying `zoom_delta` to the global factor. Fix: apply zoom in exactly **one** place — either keep `set_zoom_factor(self.zoom)` and stop egui's auto-zoom via `ctx.options_mut(|o| o.zoom_with_keyboard = false)` style guards, or read the raw `Event::Zoom` and skip `zoom_delta()`. Never both.

### A4 — ↑/↓ scroll instead of jumping (or jump when they shouldn't)
The arrow binding is gated on `let paged = self.view_mode == ViewMode::Paged;` read **before** the `ctx.input` closure. If jumps happen in Continuous → the guard is missing on that branch. If scrolling happens in Paged → the `bool` wasn't captured (you referenced `self` inside the closure, which won't compile, or you read it stale).

### A5 — Linux/CI build breaks after adding muda
The library and CI (Linux) must never see muda. Verify: `muda` is under `[target.'cfg(target_os = "macos")'.dependencies]`, `mod menu;` is `#[cfg(target_os = "macos")]`, and the `mac_menu` field + every poll/sync block are `#[cfg(target_os = "macos")]`. Prove with `cargo build --lib` and (if available) `cargo build --target x86_64-unknown-linux-gnu`.

### A6 — clippy `-D warnings` fails on the new code
Common: unused `Cow` import on a path; `unwrap()` on muda `append` (acceptable in setup, but prefer `.expect("menu append")` for a clear panic message); needless borrow in the `match ev.id().0.as_str()`. Run `cargo clippy --fix --allow-dirty` first, then hand-fix the rest.

### A7 — STUCK escalation
If a step burns 3× its estimate or 2 debug attempts: write the `[STUCK]` marker (step, symptom, attempted, needs), `git commit` the known-good state, mark dependents `[BLOCKED]`, and jump to the next independent step. The natural fault lines: muda spike (Phase 1) is independent of view/zoom logic (Phases 2–4) — if the menu is stuck, Phases 2–4 still ship and the View-menu wiring becomes the only blocked work.

---

## APPENDIX B: AGENT ASSIGNMENT MATRIX

| Phase | Title | Steps | Agent | Parallelizable | Depends on | Est. |
|------:|-------|------:|-------|----------------|-----------|-----:|
| 0 | Env & baseline | 1–12 | Coordinator | No | — | 15m |
| 1 | **muda spike** | 13–32 | Coordinator | No (critical de-risk) | 0 | 60–90m |
| 2 | Continuous view | 33–55 | Coordinator (+[P] on pagination.rs) | Partly | 1 | 45m |
| 3 | Paged + ↑/↓ | 56–78 | Coordinator (+[P] on pagination.rs) | Partly | 2 | 45m |
| 4 | Zoom + pinch | 79–100 | Coordinator | Partly (after 1) | 1 | 30m |
| 5 | Seven menus | 101–140 | Coordinator | No | 1,2,3,4 | 90m |
| 6 | Integration | 141–158 | Coordinator | No | 5 | 45m |
| 7 | Docs & ship | 159–178 | Coordinator (+[P] on docs) | Docs [P] | 6 | 45m |

**Critical path** (longest sequential chain — minimum wall-clock):
`Phase 0 → Phase 1 (spike) → Phase 2 → Phase 3 → Phase 5 → Phase 6 → Phase 7`
≈ 15m + 75m + 45m + 45m + 90m + 45m + 45m ≈ **6.0 hrs** (Phase 4's 30m overlaps Phase 2/3 GUI work for a single coordinator, so it rarely extends the path).

**Delegation notes**: the only safely-delegatable work is the pure-logic `pagination.rs` additions (Steps 33–38, 56–60) and the doc edits (Steps 159–162) — all GUI/menu steps need the Mac and live observation, so they stay with the Coordinator.

---

## APPENDIX C: QUICK REFERENCE

### C1 — muda essentials (validate exact names against the resolved 0.x)
```
Menu::new()                          → top-level menu bar container
Submenu::new("File", enabled)        → a top-level menu
MenuItem::with_id(id, text, en, accel)   → custom clickable item (emits MenuEvent)
CheckMenuItem::with_id(id,text,en,checked,accel) → checkable item; .set_checked(bool)
PredefinedMenuItem::{about,quit,close_window,minimize,maximize,copy,select_all,
                     hide,hide_others,separator}(…)  → OS-performed, no app handling
Accelerator::new(Some(Modifiers::SUPER), Code::KeyO) → ⌘O
Modifiers::{SUPER(⌘),CONTROL(⌃),SHIFT(⇧),ALT(⌥)}     combine with `|`
Code::{KeyO,KeyW,KeyF,Equal,Minus,Digit0,ArrowUp,ArrowDown}
menu.init_for_nsapp()                → install as NSApp.mainMenu (after NSApp exists)
muda::MenuEvent::receiver().try_recv()→ global channel; poll each egui frame
ev.id().0.as_str()                   → match against your ID_* consts
item.set_enabled(bool) / .set_checked(bool) → runtime mutation (per-frame sync)
```

### C2 — egui input (already in the tree; pure Rust)
```
ctx.input(|i| i.zoom_delta())  → f32; 1.0 = no pinch, >1 = zoom in, <1 = zoom out
                                 (winit PinchGesture → egui Event::Zoom, automatic)
ctx.set_zoom_factor(f32)       → global UI+text scale (clamp 0.5–4.0 via clamp_zoom)
i.key_pressed(egui::Key::ArrowUp/ArrowDown/ArrowLeft/ArrowRight/PageUp/PageDown/F11)
i.modifiers.command            → ⌘ on macOS
ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(bool))
ctx.output_mut(|o| …)          → OutputCommand::OpenUrl filter (link allow-list)
```

### C3 — View-mode state machine
```
            ⌘P(temp, removed P5) │ View▸Paged / View▸Continuous (menu)
 Continuous ──────────────────────► Paged
   ▲   default; whole body in one    │   pager.current_page(); status "Page n/N"
   │   ScrollArea; status "Continuous"│   ↑→first()  ↓→last()  ←→prev  →→next
   └──────────────────────────────────┘   First/Last menu items ENABLED (⌘↑/⌘↓)
 In Continuous: ↑/↓ scroll natively; First/Last items GREYED, page counter hidden.
 Body source: Continuous = body_after_frontmatter(doc.source); Paged = pager pages.
 Both modes: front-matter stripped, link allow-list enforced after render.
```

### C4 — Files touched
```
NEW   src/menu.rs            macOS-only NSMenu builder + MacMenu{sync} + ID_* consts
EDIT  src/main.rs            #[cfg(macos)] mod menu;
EDIT  src/app.rs             ViewMode, mac_menu field, menu-event poll, pinch, clamp_zoom,
                             arrow/view-mode intents, mode-branched render + status
EDIT  src/pagination.rs      body_after_frontmatter(), Paginator::first()/last() (+tests)
EDIT  Cargo.toml             [target.macos] muda dep; version 0.3.0; bundle long_description
EDIT  README.md CHANGELOG.md docs/threat-register.md THIRD_PARTY.json   (Librarian ripple)
```

### C5 — Per-action source of truth (no double-fire)
| Action | Menu item (accel) | Keyboard (egui) | Trackpad |
|--------|-------------------|-----------------|----------|
| Open | File▸Open… (⌘O) | ⌘O | — |
| Zoom in/out/reset | Format (⌘=/⌘−/⌘0) | ⌘=/⌘−/⌘0 | **pinch** |
| Toggle view | View▸Continuous/Paged | — (temp ⌘P removed) | — |
| First/Last page | View (⌘↑/⌘↓, Paged only) | ↑/↓ (Paged only) | — |
| Full screen | View (⌃⌘F) | F11 | — |
| Quit/Minimize/Copy/About/Close | predefined (OS-performed) | OS defaults | — |

> All custom actions funnel into the same `want_*` intent bools, collected once and acted on once per frame — a menu click and its key-equivalent collapse to a single action.

---

*S3 Battle Plan — Forged 2026-06-03*
*8 Phases. 178 Steps. The reader grows a native menu bar — and stays a reader.*
*Pure Rust from the trackpad to the title bar. No Swift was harmed.*

---

### Verification — 2026-06-04 (S3 COMPLETE)

**All Phases 0–7 executed.** Key results:

| Gate | Result |
|------|--------|
| Baseline (Phase 0) | 31 lib + 2 integration tests green, winit 0.30.13 ✓ |
| muda dep + license (Phase 1) | muda 0.15.3, Apache-2.0 OR MIT ✓ |
| Scaffold + spike (Phase 1) | `src/menu.rs` compiles, app launches without crash ✓ |
| Continuous view (Phase 2) | `body_after_frontmatter()` red→green; mode-branched render ✓ |
| Paged mode + ↑/↓ (Phase 3) | `first()`/`last()` red→green; arrow guards in place ✓ |
| Pinch-to-zoom (Phase 4) | `clamp_zoom()` + `zoom_delta()` wired; 4 bin-tests pass ✓ |
| Seven menus (Phase 5) | All IDs wired; `MacMenu::sync()` per-frame ✓ |
| Integration (Phase 6) | `make check` green; lib-only build (no muda on Linux) ✓; `cargo audit` clean (0 vulns) ✓; release 4.4 MB ✓; `.app` + `.dmg` built ✓ |
| Docs & ship (Phase 7) | README / CHANGELOG / threat-register updated; v0.3.0 ✓ |

**Final test count:** 34 lib + 4 bin + 2 integration = 40 total (was 33+2).

**Stuck / deferred:** none. All 178 steps executed or superseded by the consolidated implementation.

**Decision log (from "Decisions for Muck"):**
1. Native bar via muda — shipped. Spike succeeded first attempt.
2. About in App menu (idiomatic) — shipped.
3. Continuous default — shipped.
4. Edit menu thin (Copy + Select All) — shipped.


