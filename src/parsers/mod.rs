pub mod asciidoc;
pub mod docx;
pub mod epub;
pub mod fb2;
pub mod html;
pub mod latex;
pub mod markdown;
pub mod odt;
pub mod org;
pub mod pdf;
pub mod pptx;
pub mod rst;
pub mod typst;

use std::path::Path;

use crate::error::GentocError;
use crate::toc::Heading;

pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    ".adoc",
    ".asciidoc",
    ".docx",
    ".epub",
    ".fb2",
    ".htm",
    ".html",
    ".markdown",
    ".md",
    ".mdown",
    ".mdx",
    ".mkd",
    ".odt",
    ".org",
    ".pdf",
    ".pptx",
    ".rst",
    ".tex",
    ".typ",
    ".xhtml",
];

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
        ".md" | ".markdown" | ".mdown" | ".mkd" | ".mdx" => markdown::parse_file(path),
        ".html" | ".htm" | ".xhtml" => html::parse_file(path),
        ".docx" => docx::parse_file(path),
        ".epub" => epub::parse_file(path),
        ".fb2" => fb2::parse_file(path),
        ".odt" => odt::parse_file(path),
        ".pdf" => pdf::parse_file(path),
        ".pptx" => pptx::parse_file(path),
        ".tex" => latex::parse_file(path),
        ".typ" => typst::parse_file(path),
        ".adoc" | ".asciidoc" => asciidoc::parse_file(path),
        ".org" => org::parse_file(path),
        ".rst" => rst::parse_file(path),
        _ => Err(GentocError::UnsupportedFormat {
            ext,
            supported: SUPPORTED_EXTENSIONS.join(", "),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn routes_markdown_and_xhtml_aliases() {
        let dir = tempdir().unwrap();
        for ext in ["markdown", "mdown", "mkd", "mdx"] {
            let p = dir.path().join(format!("sample.{ext}"));
            fs::write(&p, "# Hello\n## World\n").unwrap();
            let got = extract_headings(&p).unwrap();
            assert_eq!(got, vec![Heading::new(1, "Hello"), Heading::new(2, "World")]);
        }
        let xhtml = dir.path().join("sample.xhtml");
        fs::write(&xhtml, "<html><body><h1>Title</h1></body></html>").unwrap();
        assert_eq!(
            extract_headings(&xhtml).unwrap(),
            vec![Heading::new(1, "Title")]
        );
    }
}
