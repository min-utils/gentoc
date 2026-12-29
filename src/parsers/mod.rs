pub mod docx;
pub mod epub;
pub mod html;
pub mod markdown;
pub mod pdf;

use std::path::Path;

use crate::error::GentocError;
use crate::toc::Heading;

pub const SUPPORTED_EXTENSIONS: &[&str] = &[".docx", ".epub", ".htm", ".html", ".md", ".pdf"];

pub fn extract_headings(path: &Path) -> Result<Vec<Heading>, GentocError> {
    if !path.exists() {
        return Err(GentocError::FileNotFound(path.to_path_buf()));
    }

    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| format!(".{}", s.to_ascii_lowercase()))
        .unwrap_or_default();

    match ext.as_str() {
        ".md" => markdown::parse_file(path),
        ".html" | ".htm" => html::parse_file(path),
        ".docx" => docx::parse_file(path),
        ".epub" => epub::parse_file(path),
        ".pdf" => pdf::parse_file(path),
        _ => Err(GentocError::UnsupportedFormat {
            ext,
            supported: SUPPORTED_EXTENSIONS.join(", "),
        }),
    }
}
