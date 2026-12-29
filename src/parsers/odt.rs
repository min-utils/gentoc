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
        message: format!("invalid odt archive: {e}"),
    })?;

    let mut xml = String::new();
    let mut content_xml = archive
        .by_name("content.xml")
        .map_err(|e| GentocError::Parse {
            path: path.to_path_buf(),
            message: format!("missing content.xml: {e}"),
        })?;
    content_xml.read_to_string(&mut xml)?;

    parse_content_xml(&xml).map_err(|message| GentocError::Parse {
        path: path.to_path_buf(),
        message,
    })
}

pub fn parse_content_xml(xml: &str) -> Result<Vec<Heading>, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut headings = Vec::new();
    let mut heading_level: Option<usize> = None;
    let mut current_text = String::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) if e.name().as_ref() == "text:h" => {
                heading_level = Some(extract_outline_level(e));
                current_text.clear();
            }
            Ok(Event::Text(ref e)) if heading_level.is_some() => {
                let text = e.xml_content(quick_xml::XmlVersion::default());
                current_text.push_str(&text);
            }
            Ok(Event::GeneralRef(ref e)) if heading_level.is_some() => {
                if let Some(ch) = e.resolve_char_ref().map_err(|err| err.to_string())? {
                    current_text.push(ch);
                } else if let Some(s) = quick_xml::escape::resolve_xml_entity(e.as_ref()) {
                    current_text.push_str(s);
                }
            }
            Ok(Event::End(ref e)) if e.name().as_ref() == "text:h" => {
                if let Some(level) = heading_level.take() {
                    let title = current_text.trim();
                    if !title.is_empty() {
                        headings.push(Heading::new(level, title));
                    }
                }
                current_text.clear();
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("XML parse error: {e}")),
            _ => {}
        }
        buf.clear();
    }

    Ok(headings)
}

fn extract_outline_level(e: &quick_xml::events::BytesStart<'_>) -> usize {
    for attr in e.attributes().flatten() {
        if attr.key.as_ref() == "text:outline-level" {
            if let Ok(level) = attr.value.trim().parse::<usize>() {
                return level.clamp(1, 6);
            }
        }
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_odt_headings() {
        let xml = r#"
            <office:document-content>
              <office:body><office:text>
                <text:h text:outline-level="1">Intro &amp; Overview</text:h>
                <text:p>Body text</text:p>
                <text:h text:outline-level="2">Part <text:span>One</text:span></text:h>
                <text:h text:outline-level="3">   </text:h>
                <text:h>Default Level</text:h>
              </office:text></office:body>
            </office:document-content>
        "#;
        let got = parse_content_xml(xml).unwrap();
        assert_eq!(
            got,
            vec![
                Heading::new(1, "Intro & Overview"),
                Heading::new(2, "Part One"),
                Heading::new(1, "Default Level"),
            ]
        );
    }
}
