use std::fs;
use std::path::Path;

use scraper::{Html, Selector};

use crate::error::GentocError;
use crate::toc::Heading;

pub fn parse_file(path: &Path) -> Result<Vec<Heading>, GentocError> {
    let bytes = fs::read(path)?;
    let content = String::from_utf8_lossy(&bytes);
    Ok(parse_str(&content))
}

pub fn parse_str(html: &str) -> Vec<Heading> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("h1, h2, h3, h4, h5, h6").expect("static selector is valid");
    let mut headings = Vec::new();

    for el in document.select(&selector) {
        let name = el.value().name();
        let Some(level) = name
            .as_bytes()
            .get(1)
            .map(|b| (b.wrapping_sub(b'0')) as usize)
            .filter(|l| (1..=6).contains(l))
        else {
            continue;
        };
        let title = el.text().collect::<Vec<_>>().join("").trim().to_string();
        if !title.is_empty() {
            headings.push(Heading::new(level, title));
        }
    }

    headings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_h1_through_h6_and_ignores_empty() {
        let html = r#"
            <html><body>
                <h1>Intro</h1>
                <h2>   </h2>
                <h3><span>Nested</span> Title</h3>
                <h6>Deep</h6>
            </body></html>
        "#;
        let got = parse_str(html);
        assert_eq!(
            got,
            vec![
                Heading::new(1, "Intro"),
                Heading::new(3, "Nested Title"),
                Heading::new(6, "Deep"),
            ]
        );
    }
}
