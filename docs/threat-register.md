# docdreamer — Living Threat Register

Maintained in the MoatGhost tradition: a small, **living** record of what could
hurt this project. Reviewed when dependencies change or a relevant advisory
drops. Severity uses STRIDE + CVSS-style judgement, not alarm.

Verdict legend: `MITIGATED` · `MONITORING` · `OPEN` · `N/A`

| ID | Title | Category | Severity | Status |
| -- | ----- | -------- | -------- | ------ |
| DD-2026-001 | Transitive dependency surface (~480 crates) | SUPPLY_CHAIN | MEDIUM | MONITORING |
| DD-2026-002 | `block v0.1.6` future-incompat warning | SUPPLY_CHAIN | LOW | MONITORING |
| DD-2026-003 | Hostile Markdown file (primary attack surface) | TAMPERING / DoS | MEDIUM | MITIGATED |
| DD-2026-004 | Dangerous link schemes in Markdown | SPOOFING / EoP | MEDIUM | MITIGATED |
| DD-2026-005 | egui_commonmark image features (`fetch`/`embedded_image`/`svg`) | INFO_DISCLOSURE (SSRF) | LOW | N/A (disabled) |
| DD-2026-006 | Unicode bidi override / Trojan Source in Markdown | SPOOFING | MEDIUM | MITIGATED (2026-06-03) |
| DD-2026-007 | `muda` / objc2 native menu bar (new S3 dep) | SUPPLY_CHAIN | LOW | MONITORING |

---

## DD-2026-001 — Transitive dependency surface

**Category:** SUPPLY_CHAIN · **Severity:** MEDIUM · **Status:** MONITORING

egui / eframe / winit / image / objc2 / url pull ~115 crates. Per the
crates.io audit literature, risk scales with transitive count — this is the
project's largest realistic exposure (a malicious version bump or maintainer
takeover upstream).

**Mitigations:** `cargo-deny` (advisories + licenses + sources) and `cargo-audit`
in CI, the latter re-run **daily**; Dependabot weekly PRs; `Cargo.lock` committed.
`egui_commonmark` set to `default-features = false` to prune the image subtree.
**Next review:** on any `Cargo.lock` change.

## DD-2026-002 — `block v0.1.6` future-incompat

**Category:** SUPPLY_CHAIN · **Severity:** LOW · **Status:** MONITORING

`cargo build` emits a future-incompatibility warning for `block v0.1.6` (pulled
transitively through the macOS objc/cocoa path under `rfd`/`winit`). Not a
vulnerability; it will be rejected by a future rustc.

**Mitigations:** Dependabot tracks upstream; re-check after egui/rfd bumps. No
action required until a fixed upstream lands.
**Verify:** `cargo report future-incompatibilities`.

## DD-2026-003 — Hostile Markdown file

**Category:** TAMPERING / DoS · **Severity:** MEDIUM · **Status:** MITIGATED

The opened `.md` file is the only untrusted input. Threats: OOM via huge file,
panic via malformed bytes, DoS via pathological structure, control-char
smuggling.

**Mitigations (in code):** 32 MiB size cap, regular-file-only check, UTF-8
lossy decode, C0 control-char strip + bidi/format override strip (`document.rs`);
`MAX_PAGES` cap (`pagination.rs`); native egui rendering — no HTML/web view,
so no XSS.
**Verify:** unit tests + `cargo fuzz` targets (`fuzz_document`, `fuzz_paginate`)
which **exist** in `fuzz/fuzz_targets/` and are wired into CI.

## DD-2026-004 — Dangerous link schemes

**Category:** SPOOFING / EoP · **Severity:** MEDIUM · **Status:** MITIGATED (2026-06-02)

A Markdown link such as `[x](file:///etc/passwd)` or `[y](javascript:...)` could,
if handed to the OS URL opener, do something unwanted.

**Mitigation (shipped):** a scheme allow-list (`src/links.rs`) permits only
`http` / `https` / `mailto`; every other scheme — `javascript:`, `file:`,
`data:`, `vbscript:`, schemeless/relative — is dropped at egui's single URL
choke point before eframe reaches the OS opener (`src/app.rs`, fail-closed).
**Verify:** `cargo test links::` (7 unit tests) + the manual click-test in
`battle-plan.md` Phase 6, Step 95.

## DD-2026-005 — egui_commonmark image features

**Category:** INFO_DISCLOSURE (SSRF / tracking) · **Severity:** LOW · **Status:** N/A

If the `fetch` feature were enabled, remote `![](http://…)` images would be
downloaded — an SSRF / tracking-pixel / first-open-callback vector. The
`embedded_image` and `svg` features add parser surface.

**Mitigation:** `egui_commonmark` built with `default-features = false`; `fetch`
is **never** enabled. **Policy:** enabling `fetch` requires a threat-model review
and is a deliberate decision, not a default.

## DD-2026-007 — `muda` / objc2 native menu bar

**Category:** SUPPLY_CHAIN · **Severity:** LOW · **Status:** MONITORING (2026-06-04)

`muda` 0.15 and its `objc2` / `objc2-app-kit` transitive deps added in S3 for the
native macOS `NSMenu` bar. New attack surface analysis:

- **Input path:** none. Menus act on already-loaded, already-sanitised in-memory
  state. Clicking "Open" is equivalent to pressing ⌘O — the same `rfd` dialog runs.
  No new parser, no new file read, no new network call.
- **Permissions:** menu callbacks run on the main thread under eframe's event loop,
  no elevated privileges. Predefined items (Quit, About, Minimize) are performed
  natively by the OS.
- **Supply-chain:** `muda` is MIT/Apache-2.0 (`cargo license` confirmed). Added
  under `[target.'cfg(target_os = "macos")']` — Linux CI never compiles it.
  `cargo audit` clean. `THIRD_PARTY.json` regenerated.

**Mitigations:** macOS-only target gate; `cargo-deny` + `cargo-audit` in CI;
`THIRD_PARTY.json` attributes the new deps. **Next review:** on muda version bump.

## DD-2026-006 — Unicode bidi override / Trojan Source

**Category:** SPOOFING · **Severity:** MEDIUM · **Status:** MITIGATED (2026-06-03)

Unicode bidi-control codepoints (`U+202A–202E`, `U+2066–2069`, `U+200E/200F`)
are classified as `Cf` (format), not `Cc` (control), so Rust's
`char::is_control()` returns false for them. An attacker-supplied `.md` file
could embed `U+202E` (RIGHT-TO-LEFT OVERRIDE) to make `safe.com` render while
the actual link target is reversed — the "Trojan Source" attack (CVE-2021-42574).

**Mitigation (shipped S2-1):** `is_bidi_control()` in `document.rs` strips the
full Trojan-Source set before any rendering. `sanitize()` now rejects both `Cc`
controls and `Cf` bidi overrides.
**Verify:** `cargo test document::tests::bidi_overrides_are_stripped`.
