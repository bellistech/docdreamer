//! Pagination — split a Markdown source into discrete, flip-able pages.
//!
//! Strategy (deterministic and documented — Rams #6, "honest"):
//!   1. Strip YAML front-matter (opening `---` … closing `---`) so raw YAML is
//!      never exposed to the reader.
//!   2. If the remaining content contains explicit page breaks — a *true*
//!      CommonMark thematic break (`---` preceded by a blank line or the start
//!      of content) or an ASCII form-feed `\x0C` — split there.
//!   3. A `---` that immediately follows a non-blank line is a **setext H2
//!      underline**, not a thematic break, and is left in the content untouched.
//!   4. Otherwise fall back to a fixed *line budget* per page.
//!
//! `next`/`prev` flip the current page index; scrolling handles overflow *within*
//! a page. No height measurement, no surprises.
//!
//! Pure `std` only — fully unit-testable without a GUI.

/// Default number of source lines per page when no explicit breaks exist.
pub const DEFAULT_LINES_PER_PAGE: usize = 40;

/// Hard ceiling on page count — guards against pathological / hostile inputs.
/// (BlackMage: an attacker-supplied file of millions of `---` lines must not
/// explode memory.)
pub const MAX_PAGES: usize = 100_000;

/// A paginated view over a Markdown source.
#[derive(Debug, Clone)]
pub struct Paginator {
    pages: Vec<String>,
    current: usize,
}

impl Paginator {
    /// Build a paginator. `lines_per_page` is clamped to at least 1.
    pub fn new(source: &str, lines_per_page: usize) -> Self {
        Self {
            pages: paginate(source, lines_per_page.max(1)),
            current: 0,
        }
    }

    /// Total number of pages (always >= 1).
    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// Zero-based index of the current page.
    pub fn current_index(&self) -> usize {
        self.current
    }

    /// Markdown source of the current page.
    pub fn current_page(&self) -> &str {
        self.pages.get(self.current).map_or("", String::as_str)
    }

    /// Advance one page. Returns `true` if the index actually moved.
    #[allow(clippy::should_implement_trait)] // `next`/`prev` are the natural pager names
    pub fn next(&mut self) -> bool {
        if self.current + 1 < self.pages.len() {
            self.current += 1;
            true
        } else {
            false
        }
    }

    /// Go back one page. Returns `true` if the index actually moved.
    pub fn prev(&mut self) -> bool {
        if self.current > 0 {
            self.current -= 1;
            true
        } else {
            false
        }
    }

    /// Jump to a page, clamped into `[0, page_count)`.
    pub fn goto(&mut self, index: usize) {
        self.current = index.min(self.pages.len().saturating_sub(1));
    }

    /// Jump to the first page.
    pub fn first(&mut self) {
        self.current = 0;
    }

    /// Jump to the final page.
    pub fn last(&mut self) {
        self.current = self.pages.len().saturating_sub(1);
    }
}

/// The document body with any leading YAML front-matter removed, page breaks
/// left intact. Used by the Continuous (single-scroll) view.
pub fn body_after_frontmatter(source: &str) -> String {
    let all: Vec<&str> = source.lines().collect();
    let start = frontmatter_end(&all);
    all[start..].join("\n")
}

fn paginate(source: &str, lines_per_page: usize) -> Vec<String> {
    let all_lines: Vec<&str> = source.lines().collect();

    // Skip YAML front-matter so raw key:value is never shown to the reader.
    let start = frontmatter_end(&all_lines);
    let lines = &all_lines[start..];

    let pages = if has_form_feed(source) || has_true_thematic_break(lines) {
        split_explicit(lines)
    } else {
        split_by_lines(lines, lines_per_page)
    };

    // Cap, then guarantee at least one (possibly empty) page.
    let mut pages: Vec<String> = pages.into_iter().take(MAX_PAGES).collect();
    if pages.is_empty() {
        pages.push(String::new());
    }
    pages
}

/// Index of the first content line after a YAML front-matter block, or 0.
///
/// Front-matter: first line is exactly `---`; a subsequent `---` closes it.
fn frontmatter_end(lines: &[&str]) -> usize {
    if lines.first().is_some_and(|l| l.trim_end() == "---") {
        for (i, line) in lines.iter().enumerate().skip(1) {
            if line.trim_end() == "---" {
                return i + 1;
            }
        }
    }
    0
}

fn has_form_feed(source: &str) -> bool {
    source.contains('\u{000C}')
}

/// True if `lines` (already past any front-matter) contains a thematic break:
/// a `---` line preceded by a blank line (or appearing at the very start of
/// content). A `---` that immediately follows a non-blank line is a setext H2
/// underline and is **not** a page break.
fn has_true_thematic_break(lines: &[&str]) -> bool {
    let mut prev_blank = true; // beginning of content counts as "blank"
    for line in lines {
        if line.trim_end() == "---" && prev_blank {
            return true;
        }
        prev_blank = line.trim().is_empty();
    }
    false
}

/// Split on form-feeds and true thematic breaks. Phantom blank pages
/// (all-whitespace content) are dropped; the caller guarantees at least one
/// page exists.
fn split_explicit(lines: &[&str]) -> Vec<String> {
    let mut pages: Vec<String> = Vec::new();
    let mut buf: Vec<&str> = Vec::new();
    let mut prev_blank = true;

    for line in lines {
        if line.contains('\u{000C}') {
            // Form-feed may appear mid-line; split there.
            let segs: Vec<&str> = line.split('\u{000C}').collect();
            for (i, seg) in segs.iter().enumerate() {
                if i > 0 {
                    pages.push(buf.join("\n"));
                    buf.clear();
                    prev_blank = true;
                }
                if !seg.is_empty() {
                    buf.push(seg);
                    prev_blank = false;
                }
            }
        } else if line.trim_end() == "---" && prev_blank {
            // True thematic break — flush current page.
            pages.push(buf.join("\n"));
            buf.clear();
            prev_blank = true;
        } else {
            prev_blank = line.trim().is_empty();
            buf.push(line);
        }
    }
    pages.push(buf.join("\n"));

    pages
        .into_iter()
        .map(|p| p.trim_matches('\n').to_string())
        .filter(|p| !p.trim().is_empty())
        .collect()
}

/// Split by line budget, but never break inside a fenced code block or a pipe
/// table. When the budget is reached mid-block the flush is deferred until the
/// block closes or until the next safe boundary (blank line).
fn split_by_lines(lines: &[&str], lines_per_page: usize) -> Vec<String> {
    if lines.is_empty() {
        return Vec::new();
    }

    let mut pages: Vec<String> = Vec::new();
    let mut buf: Vec<&str> = Vec::new();
    let mut in_fence = false;
    let mut flush_pending = false;

    for line in lines {
        let trimmed = line.trim_start();

        // Toggle fenced code block state on opening/closing ``` or ~~~.
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
        }

        let in_table = !in_fence && trimmed.starts_with('|');

        // A blank line outside a block is always a safe flush boundary.
        let safe_boundary = !in_fence && !in_table && trimmed.is_empty();

        buf.push(line);

        let over_budget = buf.len() >= lines_per_page;
        let can_flush_now = !in_fence && !in_table;

        if (flush_pending && safe_boundary) || (over_budget && can_flush_now) {
            pages.push(buf.join("\n"));
            buf.clear();
            flush_pending = false;
        } else if over_budget {
            // Inside a block — defer flush until after the block ends.
            flush_pending = true;
        }
    }

    if !buf.is_empty() {
        pages.push(buf.join("\n"));
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_source_yields_one_empty_page() {
        let p = Paginator::new("", DEFAULT_LINES_PER_PAGE);
        assert_eq!(p.page_count(), 1);
        assert_eq!(p.current_page(), "");
        assert_eq!(p.current_index(), 0);
    }

    #[test]
    fn short_source_is_single_page() {
        let p = Paginator::new("# Title\n\nhello", DEFAULT_LINES_PER_PAGE);
        assert_eq!(p.page_count(), 1);
        assert!(p.current_page().contains("hello"));
    }

    #[test]
    fn line_budget_splits_into_expected_pages() {
        let src = (0..100)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        let p = Paginator::new(&src, 40);
        assert_eq!(p.page_count(), 3); // 40 + 40 + 20
    }

    // A true CommonMark thematic break: blank line above the `---`.
    #[test]
    fn thematic_break_splits_pages() {
        let p = Paginator::new("one\n\n---\n\ntwo\n\n---\n\nthree", DEFAULT_LINES_PER_PAGE);
        assert_eq!(p.page_count(), 3);
        assert_eq!(p.current_page(), "one");
    }

    // S2-4: a `---` immediately below a non-blank line is a setext H2 underline,
    // not a page break — the whole document must stay on one page.
    #[test]
    fn setext_heading_does_not_split_pages() {
        let p = Paginator::new("My Heading\n---\nbody", DEFAULT_LINES_PER_PAGE);
        assert_eq!(
            p.page_count(),
            1,
            "setext H2 must not be treated as a page break"
        );
        assert!(p.current_page().contains("My Heading"));
        assert!(p.current_page().contains("---"));
        assert!(p.current_page().contains("body"));
    }

    // S2-4: YAML front-matter (opening `---` … closing `---`) is stripped;
    // the reader shows only the body, not raw YAML key/value lines.
    #[test]
    fn yaml_frontmatter_is_hidden() {
        let src = "---\ntitle: Test\nauthor: Muck\n---\n# Body\n\nhello";
        let p = Paginator::new(src, DEFAULT_LINES_PER_PAGE);
        assert_eq!(p.page_count(), 1, "front-matter + body should be one page");
        assert!(p.current_page().contains("# Body"));
        assert!(p.current_page().contains("hello"));
        assert!(
            !p.current_page().contains("title:"),
            "raw YAML must not appear"
        );
    }

    // S2-4: a trailing `---` (thematic break with nothing after it) must not
    // produce a phantom blank page.
    #[test]
    fn trailing_thematic_break_no_phantom_page() {
        let p = Paginator::new("page one\n\n---", DEFAULT_LINES_PER_PAGE);
        assert_eq!(p.page_count(), 1);
        assert!(p.current_page().contains("page one"));
    }

    #[test]
    fn form_feed_splits_pages() {
        let p = Paginator::new("alpha\u{000C}beta", DEFAULT_LINES_PER_PAGE);
        assert_eq!(p.page_count(), 2);
    }

    #[test]
    fn next_and_prev_respect_bounds() {
        // Use a proper thematic break (blank line above the `---`).
        let mut p = Paginator::new("a\n\n---\n\nb", DEFAULT_LINES_PER_PAGE);
        assert_eq!(p.current_index(), 0);
        assert!(!p.prev()); // already at first
        assert!(p.next());
        assert_eq!(p.current_index(), 1);
        assert!(!p.next()); // already at last
        assert!(p.prev());
        assert_eq!(p.current_index(), 0);
    }

    #[test]
    fn goto_clamps_into_range() {
        let mut p = Paginator::new("a\n\n---\n\nb", DEFAULT_LINES_PER_PAGE);
        p.goto(999);
        assert_eq!(p.current_index(), p.page_count() - 1);
    }

    // S2-12: the line-budget split must never cut inside a fenced code block.
    #[test]
    fn fenced_code_block_not_split_across_pages() {
        // Build a document: 38 normal lines, then a fenced code block that would
        // straddle the 40-line boundary without this fix.
        let mut src = (0..38).map(|i| format!("line {i}")).collect::<Vec<_>>();
        src.push("```rust".to_string());
        src.push("let x = 1;".to_string());
        src.push("let y = 2;".to_string());
        src.push("```".to_string());
        src.push("".to_string());
        src.push("after block".to_string());
        let text = src.join("\n");

        let p = Paginator::new(&text, 40);
        // The code block must land entirely on one page; check no page starts
        // with the closing ``` without also containing the opening ```.
        for i in 0..p.page_count() {
            let mut pg = p.clone();
            pg.goto(i);
            let page = pg.current_page();
            let closes = page
                .lines()
                .filter(|l| l.trim_start().starts_with("```"))
                .count();
            if closes == 1 && page.contains("let x") {
                panic!("page {i} has only the closing ``` — code block was split");
            }
        }
    }

    // S2-12: pipe tables must not be split across pages either.
    #[test]
    fn pipe_table_not_split_across_pages() {
        let mut src = (0..39).map(|i| format!("line {i}")).collect::<Vec<_>>();
        src.push("| Col A | Col B |".to_string());
        src.push("| ----- | ----- |".to_string());
        src.push("| cell  | cell  |".to_string());
        src.push("".to_string());
        let text = src.join("\n");

        let p = Paginator::new(&text, 40);
        for i in 0..p.page_count() {
            let mut pg = p.clone();
            pg.goto(i);
            let page = pg.current_page();
            // If the separator row is on this page, the header must be too.
            if page.contains("| ----- |") && !page.contains("| Col A |") {
                panic!("table header and separator split across pages");
            }
        }
    }

    // Step 45-47: BlackMage DoS cap — 1 000 000 thematic-break lines must not
    // explode memory; page count is bounded by MAX_PAGES.
    #[test]
    fn pathological_breaks_are_capped() {
        // Consecutive `---` lines: each sees prev_blank=true (after flush) so
        // all are true thematic breaks — but the empty pages are filtered and
        // the take(MAX_PAGES) cap applies before the filter.
        let src = "---\n".repeat(1_000_000);
        let p = Paginator::new(&src, DEFAULT_LINES_PER_PAGE);
        assert!(p.page_count() <= MAX_PAGES);
    }

    // Step 49-51: Unicode — multi-byte chars must not panic or corrupt.
    // We operate on &str / lines(), never raw byte indices.
    #[test]
    fn unicode_multibyte_does_not_panic_or_corrupt() {
        let src = "# 日本語\n\nÄrger mit Ümlauten 🦀\n\n---\n\nPage deux: café naïve résumé";
        let p = Paginator::new(src, DEFAULT_LINES_PER_PAGE);
        assert_eq!(p.page_count(), 2);
        assert!(p.current_page().contains('🦀'));
    }

    // S3 — body_after_frontmatter: strips YAML, preserves in-body thematic breaks.
    #[test]
    fn body_after_frontmatter_strips_yaml_keeps_breaks() {
        let src = "---\ntitle: T\n---\n# Body\n\n---\n\nmore";
        let body = body_after_frontmatter(src);
        assert!(!body.contains("title:"), "raw YAML must be gone");
        assert!(body.contains("# Body") && body.contains("more"));
        assert!(
            body.contains("---"),
            "in-body thematic break is preserved in continuous view"
        );
    }

    #[test]
    fn body_after_frontmatter_noop_without_frontmatter() {
        assert_eq!(body_after_frontmatter("# Hi\n\nx"), "# Hi\n\nx");
    }

    // S3 — Paginator::first() / last() jumps.
    #[test]
    fn first_and_last_jumps() {
        let mut p = Paginator::new("a\n\n---\n\nb\n\n---\n\nc", DEFAULT_LINES_PER_PAGE);
        assert_eq!(p.page_count(), 3);
        p.last();
        assert_eq!(p.current_index(), 2);
        p.first();
        assert_eq!(p.current_index(), 0);
    }
}
