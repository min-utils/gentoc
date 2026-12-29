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
    let mut fence_char: Option<char> = None;

    for line in content.lines() {
        let trimmed = line.trim();

        if let Some(active) = fence_char {
            if trimmed.starts_with(active) && trimmed.chars().take_while(|&c| c == active).count() >= 3 {
                fence_char = None;
            }
            continue;
        }

        if trimmed.starts_with("```") {
            fence_char = Some('`');
            continue;
        }
        if trimmed.starts_with("~~~") {
            fence_char = Some('~');
            continue;
        }

        let level = trimmed.bytes().take_while(|&b| b == b'#').count();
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
    fn parses_headings_and_skips_code_blocks() {
        let md = "\
# Title
## Subtitle
```bash
# not a heading
echo hi
```
~~~markdown
## also not a heading
~~~
### Section 3
#nospace
####### seven hashes
";
        let got = parse_str(md);
        assert_eq!(
            got,
            vec![
                Heading::new(1, "Title"),
                Heading::new(2, "Subtitle"),
                Heading::new(3, "Section 3"),
            ]
        );
    }
}
