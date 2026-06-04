#![no_main]
use libfuzzer_sys::fuzz_target;
use docdreamer::pagination::{Paginator, DEFAULT_LINES_PER_PAGE, MAX_PAGES};

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        let p = Paginator::new(s, DEFAULT_LINES_PER_PAGE);
        assert!(p.page_count() >= 1);
        assert!(p.page_count() <= MAX_PAGES);
        let _ = p.current_page();
    }
});
