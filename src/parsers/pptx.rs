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
        message: format!("invalid pptx archive: {e}"),
    })?;

    let mut slide_entries: Vec<(usize, String)> = Vec::new();
    for i in 0..archive.len() {
        let entry = archive.by_index(i).map_err(|e| GentocError::Parse {
            path: path.to_path_buf(),
            message: format!("archive entry error: {e}"),
        })?;
        let name = entry
            .name()
            .map_err(|e| GentocError::Parse {
                path: path.to_path_buf(),
                message: format!("invalid archive entry name: {e}"),
            })?
            .into_owned();
        if let Some(num) = parse_slide_number(&name) {
            slide_entries.push((num, name));
        }
    }
    slide_entries.sort_by_key(|(num, _)| *num);

    let mut headings = Vec::new();
    for (_, name) in slide_entries {
        let mut xml = String::new();
        let mut slide = archive.by_name(&name).map_err(|e| GentocError::Parse {
            path: path.to_path_buf(),
            message: format!("missing slide '{name}': {e}"),
        })?;
        slide.read_to_string(&mut xml)?;

        if let Some(title) = parse_slide_xml(&xml).map_err(|message| GentocError::Parse {
            path: path.to_path_buf(),
            message,
        })? {
            headings.push(Heading::new(1, title));
        }
    }

    Ok(headings)
}

fn parse_slide_number(name: &str) -> Option<usize> {
    let rest = name.strip_prefix("ppt/slides/slide")?;
    let num = rest.strip_suffix(".xml")?;
    num.parse().ok()
}

pub fn parse_slide_xml(xml: &str) -> Result<Option<String>, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut in_sp = false;
    let mut is_title_shape = false;
    let mut in_t = false;
    let mut current_text = String::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match e.name().as_ref() {
                "p:sp" => {
                    in_sp = true;
                    is_title_shape = false;
                    current_text.clear();
                }
                "p:ph" if in_sp => {
                    if is_title_placeholder(e) {
                        is_title_shape = true;
                    }
                }
                "a:t" if in_sp && is_title_shape => {
                    in_t = true;
                }
                _ => {}
            },
            Ok(Event::Empty(ref e)) if e.name().as_ref() == "p:ph" && in_sp => {
                if is_title_placeholder(e) {
                    is_title_shape = true;
                }
            }
            Ok(Event::Text(ref e)) if in_t => {
                let text = e.xml_content(quick_xml::XmlVersion::default());
                current_text.push_str(&text);
            }
            Ok(Event::End(ref e)) => match e.name().as_ref() {
                "a:t" => in_t = false,
                "p:sp" => {
                    if is_title_shape {
                        let title = current_text.trim();
                        if !title.is_empty() {
                            return Ok(Some(title.to_string()));
                        }
                    }
                    in_sp = false;
                    is_title_shape = false;
                    in_t = false;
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

    Ok(None)
}

fn is_title_placeholder(e: &quick_xml::events::BytesStart<'_>) -> bool {
    for attr in e.attributes().flatten() {
        if attr.key.as_ref() == "type" {
            return matches!(attr.value.as_ref(), "title" | "ctrTitle");
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pptx_slide_title() {
        let xml = r#"
            <p:sld><p:cSld><p:spTree>
              <p:sp>
                <p:nvSpPr><p:nvPr><p:ph type="body"/></p:nvPr></p:nvSpPr>
                <p:txBody><a:p><a:r><a:t>Not a title</a:t></a:r></a:p></p:txBody>
              </p:sp>
              <p:sp>
                <p:nvSpPr><p:nvPr><p:ph type="ctrTitle"/></p:nvPr></p:nvSpPr>
                <p:txBody><a:p><a:r><a:t>Slide </a:t></a:r><a:r><a:t>One</a:t></a:r></a:p></p:txBody>
              </p:sp>
            </p:spTree></p:cSld></p:sld>
        "#;
        assert_eq!(parse_slide_xml(xml).unwrap(), Some("Slide One".to_string()));

        let empty_xml = r#"
            <p:sld><p:cSld><p:spTree>
              <p:sp>
                <p:nvSpPr><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr>
                <p:txBody><a:p><a:r><a:t>   </a:t></a:r></a:p></p:txBody>
              </p:sp>
            </p:spTree></p:cSld></p:sld>
        "#;
        assert_eq!(parse_slide_xml(empty_xml).unwrap(), None);
    }
}
