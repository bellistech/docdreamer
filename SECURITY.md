# Security Policy

## Supported versions

`docdreamer` is pre-1.0. Only the latest `main` / tagged release receives fixes.

| Version | Supported |
| ------- | --------- |
| latest `main` / newest tag | ✅ |
| anything older | ❌ |

## Reporting a vulnerability

Report privately to **stevie@bellis.tech** — please do **not** open a public
issue for security reports. Include repro steps and, if possible, a sample
Markdown file that triggers the behavior. Expect an acknowledgement within a
few days.

## Threat model

docdreamer is an offline, single-user desktop reader. **The only untrusted
input is the Markdown file the user opens.** It makes **no network connections**
by design.

Attacker capability assumed: supplying a hostile `.md` file (e.g. one downloaded
or received from someone else).

Defenses (see `src/document.rs`, `src/pagination.rs`):

- File size capped at 32 MiB — OOM / DoS guard.
- Regular files only — directories / devices / sockets rejected.
- Invalid UTF-8 decoded lossily — hostile bytes never panic the renderer.
- C0 control characters (except `\n` / `\t`) stripped — NUL / escape-sequence
  smuggling defense.
- Pagination capped at `MAX_PAGES` — pathological-input DoS guard.
- Rendering is native egui — **no HTML, no web view, therefore no XSS.**
- `egui_commonmark` is built with `default-features = false`: image loading is
  **off**, and the remote-image `fetch` feature is **never** enabled — no SSRF,
  no tracking-pixel callbacks.

Link safety: a scheme allow-list (`src/links.rs`) permits only `http` / `https` /
`mailto`; `javascript:` / `file:` / `data:` / schemeless links are dropped before
they reach the OS URL opener (closed DD-2026-004).

## Supply-chain security

The dependency tree (~115 crates, mostly the egui/winit stack) is gated in CI:

- **`cargo-deny`** (`deny.toml`) — RustSec advisories, a permissive license
  allow-list (copyleft fails the build), and crates.io-only source pinning.
- **`cargo-audit`** — RustSec scan, re-run **daily** on a schedule so a newly
  disclosed advisory fails CI without any code change.
- **Dependabot** — weekly Rust + GitHub-Actions update PRs.
- `Cargo.lock` is committed for reproducible, audited builds.

Run the gates locally:

```bash
cargo deny check
cargo audit
```
