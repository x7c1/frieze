use syn::Attribute;

use super::{doc_parts, Description, DocPart};

/// Collects every `#[doc = ...]` attribute on `attrs` into a
/// [`Description`].
///
/// Each line follows the rustdoc convention:
///
/// - One leading space character is stripped if present (`/// foo`
///   becomes `foo`); writing `///foo` with no space leaves the line
///   unchanged.
/// - Trailing whitespace on every line is trimmed.
///
/// Lines are joined with `\n`, and the final result has its trailing
/// whitespace and blank lines trimmed away. An empty result is no
/// description at all, so the downstream constructor's "empty
/// container omitted" normalization stays consistent with what the
/// user wrote.
///
/// `#[doc(hidden)]` (the list form) is a visibility hint for rustdoc,
/// not a description source — it is ignored.
///
/// A `doc` value that is a string literal is read here. Any other value
/// (`#[doc = concat!(...)]`, `#[doc = include_str!(...)]`, ...) reaches
/// the derive unexpanded, so the macro cannot read it: it is kept as an
/// expression, and the whole description is then normalized at run
/// time (see [`Description::Runtime`]) with the same rules.
pub(crate) fn parse_doc_attrs(attrs: &[Attribute]) -> Description {
    let parts = doc_parts(attrs);
    let all_literal = parts.iter().all(|p| matches!(p, DocPart::Literal(_)));
    if all_literal {
        let raw: Vec<&str> = parts
            .iter()
            .map(|p| match p {
                DocPart::Literal(s) => s.as_str(),
                DocPart::Evaluated(_) => unreachable!("checked above"),
            })
            .collect();
        Description::Static(normalize_lines(&raw))
    } else {
        Description::Runtime(parts)
    }
}

/// Normalizes raw `doc` values into a description.
/// `frieze::__private::normalize_doc` does the same at run time; change
/// the two together.
fn normalize_lines(raw: &[&str]) -> Option<String> {
    let mut lines: Vec<&str> = Vec::new();
    for value in raw {
        // A multi-line doc value (e.g. from `#[doc = "a\nb"]`) is
        // expanded into multiple logical lines so the per-line
        // normalization applies uniformly.
        for line in value.split('\n') {
            let stripped = line.strip_prefix(' ').unwrap_or(line);
            lines.push(stripped.trim_end());
        }
    }
    // Trim trailing empty lines from the joined result.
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

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    fn doc_attr(s: &str) -> Attribute {
        parse_quote!(#[doc = #s])
    }

    /// The compile-time description of `attrs`, which must hold string
    /// literals only.
    fn static_doc(attrs: &[Attribute]) -> Option<String> {
        match parse_doc_attrs(attrs) {
            Description::Static(s) => s,
            Description::Runtime(_) => panic!("expected a compile-time description"),
        }
    }

    /// The parts of `attrs`, which must hold a value that is not a
    /// string literal, as `Literal` text or `Evaluated` token text.
    fn runtime_parts(attrs: &[Attribute]) -> Vec<String> {
        match parse_doc_attrs(attrs) {
            Description::Static(_) => panic!("expected a run-time description"),
            Description::Runtime(parts) => parts
                .iter()
                .map(|part| match part {
                    DocPart::Literal(s) => format!("literal {s:?}"),
                    DocPart::Evaluated(expr) => {
                        format!("evaluated {}", quote::ToTokens::to_token_stream(expr))
                    }
                })
                .collect(),
        }
    }

    #[test]
    fn macro_call_value_switches_to_run_time_in_attribute_order() {
        let attrs: Vec<Attribute> = vec![
            doc_attr(" first"),
            parse_quote!(#[doc = concat!("Up to ", 2000, " characters.")]),
            parse_quote!(#[doc(hidden)]),
            parse_quote!(#[doc = include_str!("body.md")]),
            doc_attr(" last"),
        ];
        assert_eq!(
            runtime_parts(&attrs),
            vec![
                r#"literal " first""#.to_string(),
                r#"evaluated concat ! ("Up to " , 2000 , " characters.")"#.to_string(),
                r#"evaluated include_str ! ("body.md")"#.to_string(),
                r#"literal " last""#.to_string(),
            ]
        );
    }

    #[test]
    fn literal_in_invisible_group_stays_compile_time() {
        let lit: syn::Expr = parse_quote!(" grouped");
        let grouped = syn::Expr::Group(syn::ExprGroup {
            attrs: Vec::new(),
            group_token: Default::default(),
            expr: Box::new(lit),
        });
        let attrs: Vec<Attribute> = vec![parse_quote!(#[doc = #grouped])];
        assert_eq!(static_doc(&attrs), Some("grouped".to_string()));
    }

    #[test]
    fn no_doc_attrs_returns_none() {
        let attrs: Vec<Attribute> = vec![];
        assert_eq!(static_doc(&attrs), None);
    }

    #[test]
    fn strips_single_leading_space() {
        let attrs = vec![doc_attr(" hello")];
        assert_eq!(static_doc(&attrs), Some("hello".to_string()));
    }

    #[test]
    fn preserves_extra_leading_spaces() {
        // Only one leading space is stripped — the second space stays.
        let attrs = vec![doc_attr("  hello")];
        assert_eq!(static_doc(&attrs), Some(" hello".to_string()));
    }

    #[test]
    fn no_leading_space_is_allowed() {
        let attrs = vec![doc_attr("hello")];
        assert_eq!(static_doc(&attrs), Some("hello".to_string()));
    }

    #[test]
    fn joins_multiple_attrs_with_newlines() {
        let attrs = vec![doc_attr(" first"), doc_attr(" second")];
        assert_eq!(static_doc(&attrs), Some("first\nsecond".to_string()));
    }

    #[test]
    fn trims_trailing_whitespace_per_line() {
        let attrs = vec![doc_attr(" trailing   ")];
        assert_eq!(static_doc(&attrs), Some("trailing".to_string()));
    }

    #[test]
    fn drops_trailing_empty_lines() {
        let attrs = vec![doc_attr(" line one"), doc_attr(""), doc_attr("")];
        assert_eq!(static_doc(&attrs), Some("line one".to_string()));
    }

    #[test]
    fn ignores_doc_hidden_list_form() {
        let attrs: Vec<Attribute> = vec![parse_quote!(#[doc(hidden)])];
        assert_eq!(static_doc(&attrs), None);
    }

    #[test]
    fn ignores_doc_alias_list_form_alongside_real_doc() {
        let real = doc_attr(" the real doc");
        let alias: Attribute = parse_quote!(#[doc(alias = "other")]);
        let attrs = vec![real, alias];
        assert_eq!(static_doc(&attrs), Some("the real doc".to_string()));
    }

    #[test]
    fn all_whitespace_returns_none() {
        let attrs = vec![doc_attr("   "), doc_attr("\t")];
        assert_eq!(static_doc(&attrs), None);
    }

    #[test]
    fn multi_line_string_literal_is_split() {
        // Equivalent to `#[doc = "line one\nline two"]`.
        let attrs = vec![doc_attr(" line one\n line two")];
        assert_eq!(static_doc(&attrs), Some("line one\nline two".to_string()));
    }
}
