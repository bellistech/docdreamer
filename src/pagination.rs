//! Pagination — split a Markdown source into discrete, flip-able pages.
//!
//! Strategy (deterministic and documented — Rams #6, "honest"):
//!   1. If the document contains explicit page breaks — a line that is exactly
//!      `---` (a Markdown thematic break) or an ASCII form-feed `\x0C` — split there.
//!   2. Otherwise fall back to a fixed *line budget* per page.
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
}

fn paginate(source: &str, lines_per_page: usize) -> Vec<String> {
    let pages = if has_explicit_breaks(source) {
        split_explicit(source)
    } else {
        split_by_lines(source, lines_per_page)
    };

    let mut pages: Vec<String> = pages.into_iter().take(MAX_PAGES).collect();
    if pages.is_empty() {
        pages.push(String::new()); // always at least one (possibly empty) page
    }
    pages
}

fn has_explicit_breaks(source: &str) -> bool {
    source.contains('\u{000C}') || source.lines().any(|l| l.trim_end() == "---")
}

fn split_explicit(source: &str) -> Vec<String> {
    let mut pages: Vec<String> = Vec::new();
    let mut buf: Vec<&str> = Vec::new();

    for line in source.split('\n') {
        if line.contains('\u{000C}') {
            for (i, seg) in line.split('\u{000C}').enumerate() {
                if i > 0 {
                    pages.push(buf.join("\n"));
                    buf.clear();
                }
                if !seg.is_empty() {
                    buf.push(seg);
                }
            }
        } else if line.trim_end() == "---" {
            pages.push(buf.join("\n"));
            buf.clear();
        } else {
            buf.push(line);
        }
    }
    pages.push(buf.join("\n"));

    pages
        .into_iter()
        .map(|p| p.trim_matches('\n').to_string())
        .collect()
}

fn split_by_lines(source: &str, lines_per_page: usize) -> Vec<String> {
    let lines: Vec<&str> = source.lines().collect();
    if lines.is_empty() {
        return Vec::new();
    }
    lines
        .chunks(lines_per_page)
        .map(|chunk| chunk.join("\n"))
        .collect()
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

    #[test]
    fn thematic_break_splits_pages() {
        let p = Paginator::new("one\n---\ntwo\n---\nthree", DEFAULT_LINES_PER_PAGE);
        assert_eq!(p.page_count(), 3);
        assert_eq!(p.current_page(), "one");
    }

    #[test]
    fn form_feed_splits_pages() {
        let p = Paginator::new("alpha\u{000C}beta", DEFAULT_LINES_PER_PAGE);
        assert_eq!(p.page_count(), 2);
    }

    #[test]
    fn next_and_prev_respect_bounds() {
        let mut p = Paginator::new("a\n---\nb", DEFAULT_LINES_PER_PAGE);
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
        let mut p = Paginator::new("a\n---\nb", DEFAULT_LINES_PER_PAGE);
        p.goto(999);
        assert_eq!(p.current_index(), p.page_count() - 1);
    }

    // Step 45-47: BlackMage DoS cap — 1 000 000 thematic-break lines must not
    // explode memory; page count is bounded by MAX_PAGES.
    #[test]
    fn pathological_breaks_are_capped() {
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
}
