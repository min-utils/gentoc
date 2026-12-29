use std::fs;
use std::path::Path;

use crate::error::GentocError;
use crate::toc::Heading;

const COMMANDS: &[(&str, usize)] = &[
    ("\\subsubsection", 5),
    ("\\subsection", 4),
    ("\\section", 3),
    ("\\chapter", 2),
    ("\\part", 1),
];

pub fn parse_file(path: &Path) -> Result<Vec<Heading>, GentocError> {
    let bytes = fs::read(path)?;
    let content = String::from_utf8_lossy(&bytes);
    Ok(parse_str(&content))
}

pub fn parse_str(content: &str) -> Vec<Heading> {
    let mut headings = Vec::new();
    let mut in_verbatim = false;

    for raw_line in content.lines() {
        let line = strip_comment(raw_line).trim();
        if line.contains("\\begin{verbatim}") {
            if !line.contains("\\end{verbatim}") {
                in_verbatim = true;
            }
            continue;
        }
        if in_verbatim {
            if line.contains("\\end{verbatim}") {
                in_verbatim = false;
            }
            continue;
        }

        for &(cmd, level) in COMMANDS {
            if let Some(after_cmd) = line.strip_prefix(cmd) {
                if after_cmd
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_alphabetic())
                {
                    continue;
                }
                let rest = after_cmd.strip_prefix('*').unwrap_or(after_cmd).trim_start();
                let rest = skip_optional_bracket(rest).trim_start();
                if let Some(title) = extract_braced(rest) {
                    let trimmed = title.trim();
                    if !trimmed.is_empty() {
                        headings.push(Heading::new(level, trimmed));
                    }
                }
                break;
            }
        }
    }

    headings
}

fn strip_comment(line: &str) -> &str {
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
        } else if ch == '%' {
            return &line[..idx];
        }
    }
    line
}

fn skip_optional_bracket(s: &str) -> &str {
    if !s.starts_with('[') {
        return s;
    }
    let mut depth = 0usize;
    for (idx, ch) in s.char_indices() {
        match ch {
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return &s[idx + 1..];
                }
            }
            _ => {}
        }
    }
    s
}

fn extract_braced(s: &str) -> Option<&str> {
    let mut chars = s.char_indices();
    let (_, first) = chars.next()?;
    if first != '{' {
        return None;
    }
    let mut depth = 1usize;
    for (idx, ch) in chars {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&s[1..idx]);
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_latex_headings() {
        let tex = r#"
\part{Part One}
\chapter{Basics}
% \section{Commented Out}
\section[Short]{Full Title}
\subsection*{Starred Sub}
\subsubsection{Deep}
\section{}
\sectionname{Not A Section}
\begin{verbatim}x\end{verbatim}
\section{After Inline Verbatim}
\begin{verbatim}
\section{Inside Verbatim}
\end{verbatim}
"#;
        let got = parse_str(tex);
        assert_eq!(
            got,
            vec![
                Heading::new(1, "Part One"),
                Heading::new(2, "Basics"),
                Heading::new(3, "Full Title"),
                Heading::new(4, "Starred Sub"),
                Heading::new(5, "Deep"),
                Heading::new(3, "After Inline Verbatim"),
            ]
        );
    }
}
