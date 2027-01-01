//! Run-time assembly of descriptions whose doc comment holds a `doc`
//! value that is not a string literal.
//!
//! `#[derive(Schema)]` normalizes a doc comment written only with
//! string literals (`///` lines) at compile time. A `doc` value such as
//! `concat!(...)` or `include_str!(...)` reaches the derive unexpanded,
//! so the derive passes every part of such a doc comment through into
//! the generated code, and these helpers assemble the description when
//! the schema is built. They apply the same rules as the derive's
//! compile-time path, documented in `docs/field-shapes/descriptions.md`.

/// Normalizes the `doc` values of one item, in attribute order, into
/// its description; `None` when it is empty, so the `description` key
/// is omitted.
pub fn normalize_doc(parts: &[&str]) -> Option<String> {
    let mut lines: Vec<&str> = Vec::new();
    for part in parts {
        for line in part.split('\n') {
            let stripped = line.strip_prefix(' ').unwrap_or(line);
            lines.push(stripped.trim_end());
        }
    }
    while matches!(lines.last(), Some(last) if last.is_empty()) {
        lines.pop();
    }
    let joined = lines.join("\n");
    let trimmed = joined.trim_end();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Composes an enum's description from its own doc and a bullet per
/// documented variant, each variant given by its OAS output name.
pub fn compose_enum_description(
    enum_doc: Option<String>,
    variants: &[(&str, Option<String>)],
) -> Option<String> {
    let bullets: Vec<String> = variants
        .iter()
        .filter_map(|(name, doc)| doc.as_deref().map(|d| (name, d)))
        .map(|(name, doc)| {
            let mut lines = doc.split('\n');
            let first = lines.next().unwrap_or("");
            let mut bullet = format!("- {name}: {first}");
            for cont in lines {
                bullet.push_str("\n  ");
                bullet.push_str(cont);
            }
            bullet
        })
        .collect();

    match (enum_doc, bullets.is_empty()) {
        (Some(doc), false) => Some(format!("{doc}\n\n{}", bullets.join("\n"))),
        (Some(doc), true) => Some(doc),
        (None, false) => Some(bullets.join("\n")),
        (None, true) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_doc_applies_the_per_line_rules() {
        assert_eq!(
            normalize_doc(&[" first  ", "  indented", "none", ""]),
            Some("first\n indented\nnone".to_string())
        );
    }

    #[test]
    fn normalize_doc_splits_multi_line_values() {
        assert_eq!(normalize_doc(&[" a\n b \n\n"]), Some("a\nb".to_string()));
    }

    #[test]
    fn normalize_doc_omits_an_empty_result() {
        assert_eq!(normalize_doc(&[]), None);
        assert_eq!(normalize_doc(&["", "   ", "\t\n "]), None);
    }

    #[test]
    fn normalize_doc_keeps_inner_blank_lines() {
        assert_eq!(normalize_doc(&[" a", "", " b"]), Some("a\n\nb".to_string()));
    }

    #[test]
    fn compose_enum_description_follows_the_rules_table() {
        let both = [
            ("active", Some("running\nright now".to_string())),
            ("idle", None),
        ];
        assert_eq!(
            compose_enum_description(Some("lifecycle".to_string()), &both),
            Some("lifecycle\n\n- active: running\n  right now".to_string())
        );
        assert_eq!(
            compose_enum_description(None, &both),
            Some("- active: running\n  right now".to_string())
        );
        let none: [(&str, Option<String>); 1] = [("idle", None)];
        assert_eq!(
            compose_enum_description(Some("lifecycle".to_string()), &none),
            Some("lifecycle".to_string())
        );
        assert_eq!(compose_enum_description(None, &none), None);
    }
}
