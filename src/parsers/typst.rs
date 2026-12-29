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
    let mut in_raw = false;

    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("```") {
            if in_raw || !rest.contains("```") {
                in_raw = !in_raw;
            }
            continue;
        }
        if in_raw || trimmed.starts_with("//") {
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
    fn parses_typst_headings() {
        let typ = "\
= H1
== H2
// = Commented
```typ = Inline raw ```
```typ
= Raw heading
```
=== H3
=no_space
=   
";
        let got = parse_str(typ);
        assert_eq!(
            got,
            vec![
                Heading::new(1, "H1"),
                Heading::new(2, "H2"),
                Heading::new(3, "H3"),
            ]
        );
    }
}
