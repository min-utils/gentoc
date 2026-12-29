use std::fs;
use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;

use crate::error::GentocError;
use crate::toc::Heading;

pub fn parse_file(path: &Path) -> Result<Vec<Heading>, GentocError> {
    let bytes = fs::read(path)?;
    let xml = String::from_utf8_lossy(&bytes);
    parse_xml(&xml).map_err(|message| GentocError::Parse {
        path: path.to_path_buf(),
        message,
    })
}

pub fn parse_xml(xml: &str) -> Result<Vec<Heading>, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut headings = Vec::new();
    let mut section_depth: usize = 0;
    let mut in_title = false;
    let mut in_p = false;
    let mut title_parts: Vec<String> = Vec::new();
    let mut current_p = String::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match e.name().as_ref() {
                "section" => section_depth += 1,
                "title" if section_depth > 0 => {
                    in_title = true;
                    title_parts.clear();
                }
                "p" if in_title => {
                    in_p = true;
                    current_p.clear();
                }
                _ => {}
            },
            Ok(Event::Text(ref e)) if in_p => {
                let text = e.xml_content(quick_xml::XmlVersion::default());
                current_p.push_str(&text);
            }
            Ok(Event::End(ref e)) => match e.name().as_ref() {
                "p" if in_p => {
                    let part = current_p.trim();
                    if !part.is_empty() {
                        title_parts.push(part.to_string());
                    }
                    in_p = false;
                    current_p.clear();
                }
                "title" if in_title => {
                    let title = title_parts.join(" ");
                    if !title.is_empty() {
                        headings.push(Heading::new(section_depth.clamp(1, 6), title));
                    }
                    in_title = false;
                    title_parts.clear();
                }
                "section" => {
                    section_depth = section_depth.saturating_sub(1);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fb2_headings() {
        let xml = r#"
            <FictionBook>
              <body>
                <section>
                  <title><p>Part 1</p><p>Beginning</p></title>
                  <section>
                    <title><p>Chapter 1</p></title>
                    <p>Content</p>
                  </section>
                  <section>
                    <title><p>   </p></title>
                  </section>
                </section>
              </body>
            </FictionBook>
        "#;
        let got = parse_xml(xml).unwrap();
        assert_eq!(
            got,
            vec![
                Heading::new(1, "Part 1 Beginning"),
                Heading::new(2, "Chapter 1"),
            ]
        );
    }
}
