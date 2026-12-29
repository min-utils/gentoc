use std::fs::File;
use std::io::Read;
use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;
use zip::ZipArchive;

use crate::error::GentocError;
use crate::parsers::html;
use crate::toc::Heading;

pub fn parse_file(path: &Path) -> Result<Vec<Heading>, GentocError> {
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file).map_err(|e| GentocError::Parse {
        path: path.to_path_buf(),
        message: format!("invalid epub archive: {e}"),
    })?;

    // 1. Prefer NCX TOC if present
    let ncx_names: Vec<String> = (0..archive.len())
        .filter_map(|i| {
            let entry = archive.by_index(i).ok()?;
            let name = entry.name().to_string();
            name.to_ascii_lowercase().ends_with(".ncx").then_some(name)
        })
        .collect();

    for name in ncx_names {
        if let Ok(mut entry) = archive.by_name(&name) {
            let mut xml = String::new();
            if entry.read_to_string(&mut xml).is_ok() {
                if let Ok(toc) = parse_ncx(&xml) {
                    if !toc.is_empty() {
                        return Ok(toc);
                    }
                }
            }
        }
    }

    // 2. Fallback: scan HTML/XHTML documents for h1-h6
    let html_names: Vec<String> = (0..archive.len())
        .filter_map(|i| {
            let entry = archive.by_index(i).ok()?;
            let name = entry.name().to_string();
            let lower = name.to_ascii_lowercase();
            (lower.ends_with(".xhtml") || lower.ends_with(".html") || lower.ends_with(".htm"))
                .then_some(name)
        })
        .collect();

    let mut headings = Vec::new();
    for name in html_names {
        if let Ok(mut entry) = archive.by_name(&name) {
            let mut content = String::new();
            if entry.read_to_string(&mut content).is_ok() {
                headings.extend(html::parse_str(&content));
            }
        }
    }

    Ok(headings)
}

pub fn parse_ncx(xml: &str) -> Result<Vec<Heading>, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut headings = Vec::new();
    let mut depth: usize = 0;
    let mut in_nav_label = false;
    let mut in_text = false;
    let mut text_buf = String::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match local_name(e.name().as_ref()) {
                b"navPoint" => depth += 1,
                b"navLabel" => in_nav_label = true,
                b"text" if in_nav_label => {
                    in_text = true;
                    text_buf.clear();
                }
                _ => {}
            },
            Ok(Event::Text(ref e)) if in_text => {
                let text = e.unescape().map_err(|err| err.to_string())?;
                text_buf.push_str(&text);
            }
            Ok(Event::End(ref e)) => match local_name(e.name().as_ref()) {
                b"text" => {
                    if in_text {
                        let title = text_buf.trim();
                        if !title.is_empty() && depth > 0 {
                            headings.push(Heading::new(depth, title));
                        }
                        text_buf.clear();
                    }
                    in_text = false;
                }
                b"navLabel" => in_nav_label = false,
                b"navPoint" => depth = depth.saturating_sub(1),
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("NCX XML parse error: {e}")),
            _ => {}
        }
        buf.clear();
    }

    Ok(headings)
}

fn local_name(raw: &[u8]) -> &[u8] {
    match raw.iter().position(|&b| b == b':') {
        Some(idx) => &raw[idx + 1..],
        None => raw,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_ncx_nav_points() {
        let ncx = r#"
            <ncx>
              <navMap>
                <navPoint id="p1">
                  <navLabel><text>Part I</text></navLabel>
                  <navPoint id="p2">
                    <navLabel><text>Chapter 1</text></navLabel>
                  </navPoint>
                </navPoint>
              </navMap>
            </ncx>
        "#;
        let got = parse_ncx(ncx).unwrap();
        assert_eq!(
            got,
            vec![Heading::new(1, "Part I"), Heading::new(2, "Chapter 1")]
        );
    }
}
