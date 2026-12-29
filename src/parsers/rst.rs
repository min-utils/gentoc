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
    let lines: Vec<&str> = content.lines().collect();
    let mut headings = Vec::new();
    let mut styles: Vec<(char, bool)> = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let cur = lines[i].trim_end();

        // Overline + title + underline
        if i + 2 < lines.len() {
            if let Some(ch) = adornment_char(cur) {
                let title = lines[i + 1].trim();
                let under = lines[i + 2].trim_end();
                if !title.is_empty()
                    && adornment_char(under) == Some(ch)
                    && cur.chars().count() >= title.chars().count()
                    && under.chars().count() >= title.chars().count()
                {
                    let level = style_level(&mut styles, (ch, true));
                    headings.push(Heading::new(level, title));
                    i += 3;
                    continue;
                }
            }
        }

        // Title + underline
        if i + 1 < lines.len() {
            let title = cur.trim();
            let under = lines[i + 1].trim_end();
            if !title.is_empty() {
                if let Some(ch) = adornment_char(under) {
                    if under.chars().count() >= title.chars().count() {
                        let level = style_level(&mut styles, (ch, false));
                        headings.push(Heading::new(level, title));
                        i += 2;
                        continue;
                    }
                }
            }
        }

        i += 1;
    }

    headings
}

fn adornment_char(line: &str) -> Option<char> {
    let mut chars = line.chars();
    let first = chars.next()?;
    if !matches!(
        first,
        '=' | '-' | '`' | ':' | '.' | '\'' | '"' | '~' | '^' | '_' | '*' | '+' | '#'
    ) {
        return None;
    }
    let count = 1 + chars.clone().count();
    if count >= 2 && chars.all(|c| c == first) {
        Some(first)
    } else {
        None
    }
}

fn style_level(styles: &mut Vec<(char, bool)>, style: (char, bool)) -> usize {
    if let Some(pos) = styles.iter().position(|&s| s == style) {
        (pos + 1).clamp(1, 6)
    } else {
        styles.push(style);
        styles.len().clamp(1, 6)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rst_headings() {
        let rst = "\
===
Doc
===

Title
=====

Sub
---

Too short
--

Another Sub
-----------
";
        let got = parse_str(rst);
        assert_eq!(
            got,
            vec![
                Heading::new(1, "Doc"),
                Heading::new(2, "Title"),
                Heading::new(3, "Sub"),
                Heading::new(3, "Another Sub"),
            ]
        );
    }
}
