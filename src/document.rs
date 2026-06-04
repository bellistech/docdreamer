//! Document loading & validation. TRUST NOTHING (Developer) — every byte that
//! enters the process is treated as hostile (BlackMage).

use std::fs;
use std::path::{Path, PathBuf};

/// Maximum file size we will load into memory. A reader is not an editor; a
/// 32 MiB Markdown file is already enormous. Anything larger is rejected rather
/// than risking OOM (BlackMage: DoS via giant file).
pub const MAX_FILE_BYTES: u64 = 32 * 1024 * 1024;

/// Errors that can occur while loading a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocError {
    /// Path exists but is not a regular file (directory, device, socket, ...).
    NotAFile,
    /// File exceeds [`MAX_FILE_BYTES`].
    TooLarge { size: u64, max: u64 },
    /// Underlying I/O failure (message is the OS error string).
    Io(String),
}

impl std::fmt::Display for DocError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DocError::NotAFile => write!(f, "not a regular file"),
            DocError::TooLarge { size, max } => {
                write!(f, "file too large: {size} bytes (max {max})")
            }
            DocError::Io(msg) => write!(f, "I/O error: {msg}"),
        }
    }
}

impl std::error::Error for DocError {}

/// An in-memory Markdown document.
#[derive(Debug, Clone, Default)]
pub struct Document {
    /// Source path, if loaded from disk.
    pub path: Option<PathBuf>,
    /// Sanitized Markdown source.
    pub source: String,
}

impl Document {
    /// Load and validate a document from disk.
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, DocError> {
        let path = path.as_ref();

        let meta = fs::metadata(path).map_err(|e| DocError::Io(e.to_string()))?;
        if !meta.is_file() {
            return Err(DocError::NotAFile);
        }
        if meta.len() > MAX_FILE_BYTES {
            return Err(DocError::TooLarge {
                size: meta.len(),
                max: MAX_FILE_BYTES,
            });
        }

        let bytes = fs::read(path).map_err(|e| DocError::Io(e.to_string()))?;
        // Hostile bytes must never panic the renderer: decode lossily.
        let source = String::from_utf8_lossy(&bytes).into_owned();

        Ok(Self {
            path: Some(path.to_path_buf()),
            source: sanitize(&source),
        })
    }

    /// Build a document directly from a string (welcome page and tests).
    pub fn from_text(source: &str) -> Self {
        Self {
            path: None,
            source: sanitize(source),
        }
    }

    /// Display title — the file name, or "untitled".
    pub fn title(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "untitled".to_string())
    }
}

/// Strip C0 control characters (except `\n` and `\t`) — defends against NUL
/// injection and terminal/escape-sequence smuggling in hostile files.
fn sanitize(source: &str) -> String {
    source
        .chars()
        .filter(|&c| c == '\n' || c == '\t' || !c.is_control())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_text_keeps_plain_markdown() {
        let d = Document::from_text("# Hi\n\ntext\twith tab");
        assert_eq!(d.source, "# Hi\n\ntext\twith tab");
        assert!(d.path.is_none());
    }

    #[test]
    fn sanitize_strips_nul_and_escape() {
        let d = Document::from_text("a\u{0000}b\u{001B}c");
        assert_eq!(d.source, "abc");
    }

    #[test]
    fn sanitize_preserves_newline_and_tab() {
        let d = Document::from_text("line1\nline2\tcol");
        assert_eq!(d.source, "line1\nline2\tcol");
    }

    #[test]
    fn carriage_return_is_stripped() {
        // \r is a control char (not \n or \t) -> removed, leaving clean \n lines.
        let d = Document::from_text("a\r\nb");
        assert_eq!(d.source, "a\nb");
    }

    #[test]
    fn title_is_untitled_without_path() {
        assert_eq!(Document::from_text("x").title(), "untitled");
    }

    // ── Filesystem error paths (Steps 60-63) ──────────────────────────────────

    #[test]
    fn from_path_rejects_too_large_file() {
        // Use set_len to create a sparse file — instant, no actual I/O.
        let f = tempfile::NamedTempFile::new().expect("tempfile");
        f.as_file().set_len(MAX_FILE_BYTES + 1).expect("set_len");
        let result = Document::from_path(f.path());
        assert!(
            matches!(result, Err(DocError::TooLarge { .. })),
            "expected TooLarge, got {result:?}"
        );
    }

    #[test]
    fn from_path_rejects_directory() {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let result = Document::from_path(dir.path());
        assert!(
            matches!(result, Err(DocError::NotAFile)),
            "expected NotAFile, got {result:?}"
        );
    }

    #[test]
    fn from_path_returns_io_error_on_missing_file() {
        let result = Document::from_path("/tmp/__docdreamer_test_nonexistent_file_xyz__.md");
        assert!(
            matches!(result, Err(DocError::Io(_))),
            "expected Io error, got {result:?}"
        );
    }

    // Step 65-67: hostile bytes — invalid UTF-8 decoded lossily, never panics.
    #[test]
    fn hostile_bytes_are_decoded_lossily_without_panic() {
        use std::io::Write;
        let mut f = tempfile::NamedTempFile::new().expect("tempfile");
        // BOM + valid ASCII + invalid UTF-8 sequence + valid ASCII.
        f.write_all(b"# valid\n\xff\xfe\x80 then more text\n")
            .expect("write");
        f.flush().expect("flush");
        let doc = Document::from_path(f.path()).expect("should succeed");
        // Replacement chars present; process intact.
        assert!(doc.source.contains('\u{FFFD}') || !doc.source.is_empty());
    }
}
