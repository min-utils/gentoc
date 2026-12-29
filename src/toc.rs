#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    pub level: usize,
    pub title: String,
}

impl Heading {
    pub fn new(level: usize, title: impl Into<String>) -> Self {
        Self {
            level,
            title: title.into(),
        }
    }
}

/// Convert a heading title into a Markdown anchor slug, preserving Unicode word characters.
pub fn slugify(title: &str) -> String {
    let mut slug = String::with_capacity(title.len());
    let mut pending_dash = false;

    for ch in title.to_lowercase().chars() {
        if ch.is_alphanumeric() || ch == '_' || ch == '-' {
            if pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            pending_dash = false;
            slug.push(ch);
        } else if ch.is_whitespace() && !slug.is_empty() {
            pending_dash = true;
        }
    }

    slug
}

pub fn format_toc(headings: &[Heading]) -> String {
    headings
        .iter()
        .map(|h| {
            let indent = "  ".repeat(h.level.saturating_sub(1));
            let slug = slugify(&h.title);
            format!("{indent}- [{}](#{slug})", h.title)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_preserves_vietnamese_and_normalizes_whitespace() {
        assert_eq!(slugify("1. Cài đặt"), "1-cài-đặt");
        assert_eq!(slugify("  Hello,   World!  "), "hello-world");
        assert_eq!(slugify("Section_2: A - B"), "section_2-a---b");
    }

    #[test]
    fn format_toc_indents_by_level() {
        let headings = vec![
            Heading::new(1, "Giới thiệu"),
            Heading::new(2, "1. Cài đặt"),
            Heading::new(3, "Trên Linux"),
        ];
        let expected = "\
- [Giới thiệu](#giới-thiệu)
  - [1. Cài đặt](#1-cài-đặt)
    - [Trên Linux](#trên-linux)";
        assert_eq!(format_toc(&headings), expected);
    }
}
