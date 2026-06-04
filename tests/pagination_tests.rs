//! Integration tests — exercise the public `docdreamer` library API the way the
//! binary does.

use docdreamer::document::Document;
use docdreamer::pagination::{Paginator, DEFAULT_LINES_PER_PAGE};

#[test]
fn welcome_like_document_paginates_on_thematic_break() {
    let doc = Document::from_text("intro\n\n---\n\nbody");
    let pager = Paginator::new(&doc.source, DEFAULT_LINES_PER_PAGE);
    assert_eq!(pager.page_count(), 2);
}

#[test]
fn navigation_round_trip() {
    // Use true thematic breaks (blank line above ---) per CommonMark.
    let doc = Document::from_text("p1\n\n---\n\np2\n\n---\n\np3");
    let mut pager = Paginator::new(&doc.source, DEFAULT_LINES_PER_PAGE);
    assert_eq!(pager.page_count(), 3);
    assert!(pager.next());
    assert!(pager.next());
    assert_eq!(pager.current_index(), 2);
    assert!(!pager.next());
    pager.goto(0);
    assert_eq!(pager.current_index(), 0);
}
