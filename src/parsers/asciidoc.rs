use std::fs;
use std::path::Path;

use crate::error::GentocError;
use crate::toc::Heading;

pub fn parse_file(path: &Path) -> Result<Vec<Heading>, GentocError> {
    let bytes = fs::read(path)?;
    let content = String::from_utf8_lossy(&bytes);
    Ok(parse_str(&content))
}

pub fn parse_str(content: &str) -> Vec<Heading> {
    let mut headings = Vec::new();
    let mut block_delim: Option<&'static str> = None;

    for line in content.lines() {
        let trimmed = line.trim();

        if let Some(delim) = block_delim {
            if trimmed == delim {
                block_delim = None;
            }
            continue;
        }

        if trimmed == "----" {
            block_delim = Some("----");
            continue;
        }
        if trimmed == "...." {
            block_delim = Some("....");
            continue;
        }
        if trimmed.starts_with("//") {
            continue;
        }

        let level = trimmed.bytes().take_while(|&b| b == b'=').count();
        if (1..=6).contains(&level) {
            let rest = &trimmed[level..];
            if let Some(after_ws) = rest.strip_prefix(|c: char| c.is_whitespace()) {
                let title = after_ws.trim();
                if !title.is_empty() {
                    headings.push(Heading::new(level, title));
                }
            }
        }
    }

    headings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_asciidoc_headings() {
        let adoc = "\
= Title
== Section
// == Commented
----
== Not a heading
----
....
=== Literal block
....
=== Sub
=nospace
=   
";
        let got = parse_str(adoc);
        assert_eq!(
            got,
            vec![
                Heading::new(1, "Title"),
                Heading::new(2, "Section"),
                Heading::new(3, "Sub"),
            ]
        );
    }
}
