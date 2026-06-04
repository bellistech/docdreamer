#![no_main]
use libfuzzer_sys::fuzz_target;
use docdreamer::document::Document;

fuzz_target!(|data: &[u8]| {
    // Test from_text (sanitize path)
    if let Ok(s) = std::str::from_utf8(data) {
        let d = Document::from_text(s);
        // C0 controls (except \n \t) must be stripped
        for c in d.source.chars() {
            if c.is_control() {
                assert!(c == '\n' || c == '\t', "unexpected control: {:?}", c);
            }
        }
    }
});
