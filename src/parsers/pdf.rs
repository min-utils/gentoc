use std::collections::HashSet;
use std::path::Path;

use lopdf::{Document, Object, ObjectId};

use crate::error::GentocError;
use crate::toc::Heading;

const MAX_OUTLINE_DEPTH: usize = 64;

pub fn parse_file(path: &Path) -> Result<Vec<Heading>, GentocError> {
    let doc = Document::load(path).map_err(|e| GentocError::Parse {
        path: path.to_path_buf(),
        message: format!("failed to load PDF: {e}"),
    })?;

    Ok(extract_outline(&doc))
}

pub fn extract_outline(doc: &Document) -> Vec<Heading> {
    let mut headings = Vec::new();
    let Ok(catalog) = doc.catalog() else {
        return headings;
    };
    let Ok(outlines_ref) = catalog.get(b"Outlines").and_then(Object::as_reference) else {
        return headings;
    };
    let Ok(outlines_dict) = doc.get_dictionary(outlines_ref) else {
        return headings;
    };
    let Ok(first_ref) = outlines_dict.get(b"First").and_then(Object::as_reference) else {
        return headings;
    };

    let mut visited = HashSet::new();
    walk_outline(doc, first_ref, 1, &mut visited, &mut headings);
    headings
}

fn walk_outline(
    doc: &Document,
    start: ObjectId,
    level: usize,
    visited: &mut HashSet<ObjectId>,
    out: &mut Vec<Heading>,
) {
    if level > MAX_OUTLINE_DEPTH {
        return;
    }

    let mut current = Some(start);
    while let Some(id) = current {
        if !visited.insert(id) {
            break;
        }
        let Ok(dict) = doc.get_dictionary(id) else {
            break;
        };
        if let Ok(title_obj) = dict.get(b"Title") {
            let title = decode_pdf_string(doc, title_obj);
            let trimmed = title.trim();
            if !trimmed.is_empty() {
                out.push(Heading::new(level, trimmed));
            }
        }
        if let Ok(first_child) = dict.get(b"First").and_then(Object::as_reference) {
            walk_outline(doc, first_child, level + 1, visited, out);
        }
        current = dict.get(b"Next").and_then(Object::as_reference).ok();
    }
}

fn decode_pdf_string(doc: &Document, obj: &Object) -> String {
    let resolved = match obj {
        Object::Reference(id) => doc.get_object(*id).unwrap_or(obj),
        other => other,
    };
    let bytes = match resolved {
        Object::String(b, _) => b.as_slice(),
        _ => return String::new(),
    };
    // UTF-16BE BOM
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let u16s: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&u16s);
    }
    String::from_utf8_lossy(bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::{dictionary, StringFormat};

    #[test]
    fn decodes_utf8_and_utf16be_strings() {
        let doc = Document::with_version("1.5");
        let utf8 = Object::String(b"Chapter 1".to_vec(), StringFormat::Literal);
        assert_eq!(decode_pdf_string(&doc, &utf8), "Chapter 1");

        let mut utf16 = vec![0xFE, 0xFF];
        for unit in "Mục 1".encode_utf16() {
            utf16.extend_from_slice(&unit.to_be_bytes());
        }
        let obj = Object::String(utf16, StringFormat::Hexadecimal);
        assert_eq!(decode_pdf_string(&doc, &obj), "Mục 1");
    }

    #[test]
    fn walks_nested_outline_and_guards_against_cycles() {
        let mut doc = Document::with_version("1.5");
        let child_id = doc.add_object(dictionary! {
            "Title" => Object::String(b"Section 1.1".to_vec(), StringFormat::Literal),
        });
        let parent_id = doc.add_object(dictionary! {
            "Title" => Object::String(b"Chapter 1".to_vec(), StringFormat::Literal),
            "First" => child_id,
        });
        // Introduce a vertical cycle: child.First -> parent
        if let Ok(child_dict) = doc.get_dictionary_mut(child_id) {
            child_dict.set("First", parent_id);
        }
        let outlines_id = doc.add_object(dictionary! {
            "First" => parent_id,
        });
        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Outlines" => outlines_id,
        });
        doc.trailer.set("Root", catalog_id);

        let got = extract_outline(&doc);
        assert_eq!(
            got,
            vec![
                Heading::new(1, "Chapter 1"),
                Heading::new(2, "Section 1.1"),
            ]
        );
    }
}
