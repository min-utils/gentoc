use std::fs::File;
use std::io::Read;
use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;
use zip::ZipArchive;

use crate::error::GentocError;
use crate::toc::Heading;

pub fn parse_file(path: &Path) -> Result<Vec<Heading>, GentocError> {
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file).map_err(|e| GentocError::Parse {
        path: path.to_path_buf(),
        message: format!("invalid docx archive: {e}"),
    })?;

    let mut xml = String::new();
    let mut doc_xml = archive
        .by_name("word/document.xml")
        .map_err(|e| GentocError::Parse {
            path: path.to_path_buf(),
            message: format!("missing word/document.xml: {e}"),
        })?;
    doc_xml.read_to_string(&mut xml)?;

    parse_document_xml(&xml).map_err(|message| GentocError::Parse {
        path: path.to_path_buf(),
        message,
    })
}

fn parse_heading_level(style_val: &str) -> Option<usize> {
    let lower = style_val.to_ascii_lowercase();
    let rest = lower.strip_prefix("heading")?;
    let trimmed = rest.trim();
    let level: usize = trimmed.parse().ok()?;
    (1..=6).contains(&level).then_some(level)
}

pub fn parse_document_xml(xml: &str) -> Result<Vec<Heading>, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut headings = Vec::new();
    let mut in_paragraph = false;
    let mut in_text = false;
    let mut heading_level: Option<usize> = None;
    let mut current_text = String::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match e.name().as_ref() {
                b"w:p" => {
                    in_paragraph = true;
                    heading_level = None;
                    current_text.clear();
                }
                b"w:t" if in_paragraph && heading_level.is_some() => {
                    in_text = true;
                }
                b"w:pStyle" if in_paragraph => {
                    heading_level = extract_val_attr(e);
                }
                _ => {}
            },
            Ok(Event::Empty(ref e)) if e.name().as_ref() == b"w:pStyle" && in_paragraph => {
                heading_level = extract_val_attr(e);
            }
            Ok(Event::Text(ref e)) if in_text => {
                let text = e.unescape().map_err(|err| err.to_string())?;
                current_text.push_str(&text);
            }
            Ok(Event::End(ref e)) => match e.name().as_ref() {
                b"w:t" => in_text = false,
                b"w:p" => {
                    if let Some(level) = heading_level.take() {
                        let title = current_text.trim();
                        if !title.is_empty() {
                            headings.push(Heading::new(level, title));
                        }
                    }
                    in_paragraph = false;
                    in_text = false;
                    current_text.clear();
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("XML parse error: {e}")),
            _ => {}
        }
        buf.clear();
    }

    Ok(headings)
}

fn extract_val_attr(e: &quick_xml::events::BytesStart<'_>) -> Option<usize> {
    for attr in e.attributes().flatten() {
        if attr.key.as_ref() == b"w:val" {
            let val = String::from_utf8_lossy(&attr.value);
            return parse_heading_level(&val);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_docx_heading_paragraphs() {
        let xml = r#"
            <w:document>
              <w:body>
                <w:p>
                  <w:pPr><w:pStyle w:val="Heading1"/></w:pPr>
                  <w:r><w:t>Chương 1</w:t></w:r>
                </w:p>
                <w:p>
                  <w:pPr><w:pStyle w:val="Normal"/></w:pPr>
                  <w:r><w:t>Body text</w:t></w:r>
                </w:p>
                <w:p>
                  <w:pPr><w:pStyle w:val="Heading 2"/></w:pPr>
                  <w:r><w:t>Mục </w:t></w:r>
                  <w:r><w:t>1.1</w:t></w:r>
                </w:p>
              </w:body>
            </w:document>
        "#;
        let got = parse_document_xml(xml).unwrap();
        assert_eq!(
            got,
            vec![Heading::new(1, "Chương 1"), Heading::new(2, "Mục 1.1")]
        );
    }
}
