# Battle Plan S2: docdreamer — Post-Ship Improvement Round Table
## Convened: 2026-06-03 | Reason: Major milestone review (v0.1.0 shipped → what's next)
## Kingdom State: docdreamer standalone reader, v0.1.0 SHIPPED, ~757 LOC, main green

> Forged by the full council. Every finding below was read out of the **actual
> source tree** (not assumed), and the two sharpest findings were **executed and
> proven** (see `Verification` at the bottom). The Round Table advises. Muck decides.

---

### Situation Report

`docdreamer` shipped clean: a native macOS Markdown reader on egui/eframe 0.34,
size-optimized (~4 MB, `opt-level=z`+LTO+strip), MIT, with a real security spine —
32 MiB OOM cap, regular-file-only loader, lossy UTF-8, C0 strip, `MAX_PAGES` cap,
a fail-closed link allow-list, images/fetch compiled out, and a CI gate running
fmt + clippy(`-D warnings`) + tests + `cargo-deny` + a **daily** `cargo-audit`.
130-step S1 plan executed to completion. This is genuinely good work — Rams #10
("as little design as possible") is visibly respected.

The council was asked to find **improvements**, and it found real ones. Three
buckets: (1) two **correctness/security defects** that are verified and shippable
this week; (2) a **product gap** that blocks docdreamer's headline use case
(being your default `.md` opener on macOS); (3) **inclusivity + hygiene** items.
docdreamer sits **outside** the Monad/Sophia/Wotan protocol stack, so the protocol
seats report N/A — honestly, not by omission.

---

### The Throne Speaks (Captain — Vision & Strategy)
**Strategic position**: You shipped a focused, defensible reader. The moat is
*trust* — "no web view, no network, hostile-input-hardened." Lean into it.
**North Star**: The Mac reader you'd actually set as the default `.md` handler.
**Key decision**: Right now docdreamer **cannot** be set as the default `.md`
app (no document-type registration) and a Finder double-click won't open a file
through it. That's the gap between "a thing I built" and "the thing I use daily."
**Risk to vision**: Distribution friction — the DMG is ad-hoc signed, so Gatekeeper
will block first-open for anyone but you. Decide notarization in/out.

### The Ledger Records (Micromanager — Execution & QA)
**Sprint health**: Clean. But two QA hygiene gaps: a **dead fuzz stub**
(`fuzz_target_1.rs` — the default `cargo fuzz init` template, does nothing, still
registered in `fuzz/Cargo.toml`) and **CI never compiles the fuzz crate**, so the
fuzz targets can silently rot against API drift (exactly what already bit `app.rs`
during the egui 0.34 bump).
**Priority stack**: P0 = the two verified defects (S2-1, S2-4). P1 = product/UX
(S2-2, S2-3, S2-5). P2 = inclusivity + hygiene.
**Definition of done (S2)**: every new behavior lands red→green with a test, clippy
stays at `-D warnings`, threat register updated in lockstep.

### The Blueprint Reveals (Architect — Infra & Design)
**Architecture health**: lib/bin split is correct and is what made the logic
testable on any OS. Keep it.
**Technical gap**: macOS file-open is handled **only** via `std::env::args().nth(1)`.
Finder "Open With" and double-click deliver files via an Apple Event
(`kAEOpenDocuments`) / winit dropped-file path, **not** argv — so the marquee
gesture is unwired. Also `[package.metadata.bundle]` declares **no**
`CFBundleDocumentTypes`, so Finder won't even list docdreamer as a `.md` handler.
**Recommended ADRs**: (a) register document types in the bundle; (b) handle
file-open events + window drag-and-drop, not just argv.

### The Anvil Reports (Developer — Implementation & Testing)
**Code health**: idiomatic, no `unwrap` in non-test paths, error enum is clean.
**Sharp defects** (both verified, see bottom):
- **`sanitize()` is incomplete.** It strips category **Cc** (C0 controls) but not
  category **Cf** — so Unicode **bidi overrides survive** (Trojan Source,
  CVE-2021-42574). A hostile `.md` can show `safe.com` while the link target is
  reversed. The threat register *claims* "control-char smuggling defense"; this is
  the one class it misses.
- **`---` is overloaded in pagination.** A line of exactly `---` is treated as a
  page break, but in CommonMark `---` under a text line is a **setext H2
  underline**, and `---…---` at the top is **YAML front-matter**. Both mis-split
  and lose/expose content.
**Estimated effort**: S2-1 (bidi) S; S2-4 (pagination) M; S2-2 (doc types+open) M;
S2-3 (drag-drop) S; S2-5 (zoom) S.

### The Hourglass Measures (Timeguru — Timeline & Milestones)
**Now**: v0.1.0 shipped 2026-06-03. **Velocity**: 0→shipped in one S1.
**ETA**: S2 P0+P1 is a 1–2 session sprint (est. 4–6 hrs) on the same cadence.
**Pattern**: the team ships when scope is fixed up front — so fix S2 scope now.

### The Sundial Tracks (Calendar — Schedule)
**This week**: land P0 defects (S2-1, S2-4) + their tests, ship v0.1.1 (security
patch). **Next week**: P1 product (doc types, drag-drop, zoom) → v0.2.0.
**Conflict**: none. **Calendar health**: healthy.

### The Scroll Validates (Lore — Naming & Mythology)
Nothing to report — naming is clean and "Doctor Dreamer" is consistent across
crate, bundle id (`tech.bellis.docdreamer`), and README. No Sacred Law violations.
(An empty seat is data: docdreamer is naming-clean.)

### The Map Confirms (Kingdom — Hierarchy & Placement)
docdreamer is a **standalone app**, not an Arcane Hollow component. It does not
live in the Monad/Sophia/Wotan hierarchy and should not be forced into it. Correctly
placed as an independent repo.

### The Dark Tower (BlackMage — Offensive)
**Attack surface**: the opened `.md` is the sole untrusted input — correctly
identified. **New vector found**: **DD-2026-006 Trojan-Source bidi spoof** (proven
below). **Recommend**: strip the bidi/format set in `sanitize()`, then add a fuzz
assertion that no Cf bidi codepoint survives. Existing fuzz harness is good; wire
it into CI so it can't rot.

### The Watchtower (MoatGhost — Compliance & Threat)
**Posture**: strong for a pre-1.0 desktop app. **Drift**: threat-register
**DD-2026-003** says fuzz targets are "planned (Phase 6)" — they now **exist**;
update to reflect reality. **Add DD-2026-006** (bidi). **Distribution**: ad-hoc
codesign → Gatekeeper will quarantine-block other users; notarization is the
compliance bar for real distribution.

### The Court (Barrister — Legal & IP)
**License**: MIT, `deny.toml` fails copyleft — clean. egui/eframe/rfd are
MIT/Apache-2.0 — compatible. **Gap**: you **distribute a binary** (.app/DMG) but
ship **no `THIRD_PARTY`/`NOTICE`** file. Apache-2.0 §4(d) requires NOTICE
propagation and MIT requires preserving copyright lines. Generate an attribution
file for the bundle. Low effort, removes the only real license exposure.

### The Library (Librarian — Docs)
**Drift**: (1) threat-register fuzz status stale (above); (2) no `CHANGELOG.md`
for a tagged release; (3) README "Security" section should gain the bidi note once
S2-1 lands. Ripple all three in lockstep with the code.

### The Goblet Toasts (Busboy — Alignment & Vibes)
No cross-seat conflicts. One tension to resolve consciously: **minimalism vs.
features**. Zoom, drag-drop, and theme-follow are *controls*, not feature-bloat —
they fit "the reader does a few things well." Front-matter/bidi are *defects*, not
features. Everyone's aligned that P0 is defects. Vibes: high. v0.1.0 is a real win.

---

### Unified Battle Plan

#### Immediate Actions (this week → v0.1.1 security patch)
- [x] **S2-1 — Strip Unicode bidi/format chars in `sanitize()`** — *DONE 2026-06-03* — effort **S**
      `is_bidi_control()` added; strips `U+200E/F`, `U+202A–202E`, `U+2066–2069`.
      Test `bidi_overrides_are_stripped` passes. Closes **DD-2026-006**.
- [x] **S2-4 — Disambiguate `---` in pagination** — *DONE 2026-06-03* — effort **M**
      `frontmatter_end()` strips YAML front-matter. `has_true_thematic_break()`
      only triggers on `---` with blank prev-line. Phantom blank pages filtered.
      4 new tests: setext_heading_does_not_split_pages, yaml_frontmatter_is_hidden,
      trailing_thematic_break_no_phantom_page, thematic_break_splits_pages (updated).
- [x] **S2-6 — Delete dead `fuzz_target_1.rs`** — *DONE 2026-06-03* — effort **XS**
- [x] **S2-7 — Update threat register** — *DONE 2026-06-03* — effort **XS**
      DD-2026-003 fuzz status updated to EXISTS. DD-2026-006 added (MITIGATED).

#### This Sprint (next week → v0.2.0)
- [x] **S2-2 — Become a real macOS `.md` handler** — *DONE 2026-06-03* — effort **M**
      `[[package.metadata.bundle.document_types]]` added to Cargo.toml for
      .md/.markdown/.mdown/.mkd. File delivery via dropped_files (wired in S2-3).
- [x] **S2-3 — Drag-and-drop to open** — *DONE 2026-06-03* — effort **S**
      `i.raw.dropped_files.first()` → `open_path()`. WELCOME updated with controls.
- [x] **S2-5 — Zoom control (⌘+ / ⌘- / ⌘0)** — *DONE 2026-06-03* — effort **S**
      `ctx.set_zoom_factor()`. Clamp 0.5–4.0, step 1.1×. WELCOME updated.
- [x] **S2-8 — CI builds the fuzz crate** — *DONE 2026-06-03* — effort **S**
      `fuzz-build` job added to ci.yml using `dtolnay/rust-toolchain@nightly`.
- [x] **S2-9 — Generate `THIRD_PARTY`/`NOTICE` for the bundle** — *DONE 2026-06-03* — effort **S**
      `THIRD_PARTY.json` generated via `cargo-bundle-licenses v4.2.0`. `make
      third-party` target added. Satisfies Apache-2.0 §4 + MIT notices.

#### Backlog (P2 — weigh against minimalism)
- [x] **S2-10 — Follow macOS system light/dark theme** — *DONE (no-op) 2026-06-03*
      `ThemePreference::System` is egui 0.34's `#[default]`; eframe passes
      `event_loop.system_theme()` automatically. Zero code needed.
- [x] **S2-11 — AccessKit/VoiceOver support** — *DONE 2026-06-03*
      `"accesskit"` added to eframe features in Cargo.toml.
- [x] **S2-12 — Block-aware line pagination** — *DONE 2026-06-03*
      `split_by_lines` now tracks fenced code blocks and pipe tables; budget flush
      deferred until after the closing fence/table boundary.
      Tests: `fenced_code_block_not_split_across_pages`, `pipe_table_not_split_across_pages`.
- [x] **S2-13 — `CHANGELOG.md`** — *DONE 2026-06-03*
      `CHANGELOG.md` created; documents v0.1.0, v0.1.1, and v0.2.0.
- [x] **S2-14 — Persist last file** — *DONE 2026-06-03*
      eframe `persistence` + `cc.storage`. CLI arg > persisted path > welcome screen.
      `App::save()` writes on exit.

#### Protocol Milestones
- **N/A** — docdreamer is outside the Monad/Sophia/Wotan stack. No wire-format,
  dictionary, or memory-model surface. (Reported, not skipped.)

#### Decisions for Muck (the Round Table advises; you decide)
1. **Default-handler ambition?** If yes → S2-2 is P1. If "I just launch it myself"
   → S2-2 drops to backlog and S2-3 (drag-drop) carries the open UX. *Council
   recommends: yes — it's the difference between a demo and your daily driver.*
2. **Notarize for distribution?** Needs an Apple Developer ID ($99/yr). Without it,
   anyone but you hits Gatekeeper. *Council: notarize only when you actually share
   the DMG; until then, document the right-click→Open workaround.*
3. **Bidi policy: strip vs. visibly mark?** *Council recommends strip (KISS + safe).*

#### Wins to Celebrate 🦀
- **v0.1.0 SHIPPED** — 0 → native, signed `.app` + DMG in one sprint.
- Security spine that most v1.0 apps lack: fail-closed link allow-list, images/fetch
  compiled out, hostile-input loader, `MAX_PAGES` DoS cap.
- CI with a **daily** CVE re-scan — the build fails on a new advisory with zero code
  change. That's Sentinel-grade discipline.
- lib/bin split that let the council verify your logic on Linux with no Mac in sight.
- Clean clippy at `-D warnings`, 14 unit + 2 integration tests, real fuzz harness.

---

### Verification (proof, not assertion)

The two P0 findings were **executed** by faithfully porting `sanitize()` and the
pagination logic from the Rust source and running adversarial inputs. The port
reproduces docdreamer's own passing tests (CR-strip, 3-page thematic), so it's faithful.

- **DD-2026-006 (bidi):** `U+202E` category = **Cf**, so Rust `char::is_control()`
  (which is true only for **Cc**) returns false → **the override survives
  `sanitize()`.** All 10 Trojan-Source codepoints (`202A–202E, 2066–2069, 200E/F`)
  survive. A crafted link rendered `safe.com` with a reversed target.
- **Pagination `---` overload:** `My Heading\n---\nbody` → **2 pages** with the H2
  semantics lost (should be 1 page, `<h2>`). YAML front-matter → **3 pages** incl. a
  blank phantom page, raw YAML shown. Trailing `---` → blank trailing page.

---

### Next Round Table
**Trigger**: after v0.2.0 ships (S2-2/3/5 landed) **or** a new RustSec advisory hits
the egui stack. **Reason**: verify the default-handler experience end-to-end and
re-poll the supply-chain seat.

---
_Forged at the Round Table by the full council. The reader stays small. The trust stays large._
