use proc_macro2::TokenStream;
use quote::quote;

use super::{description_token, Description};

/// Builds the `Option<String>` token of the enum-level description:
/// the enum's doc plus a bullet per documented variant, as
/// [`compose_enum_description`] lays them out.
///
/// When every input is [`Description::Static`] the composition happens
/// here and the result is emitted as a literal. Otherwise the inputs
/// are emitted as `Option<String>` expressions and composed at run time
/// by `::frieze::__private::compose_enum_description`.
pub(crate) fn enum_description_token(
    enum_doc: &Description,
    variants: &[(String, Description)],
) -> TokenStream {
    let static_variants: Option<Vec<(String, Option<String>)>> = variants
        .iter()
        .map(|(name, doc)| match doc {
            Description::Static(s) => Some((name.clone(), s.clone())),
            Description::Runtime(_) => None,
        })
        .collect();
    match (enum_doc, static_variants) {
        (Description::Static(enum_doc), Some(static_variants)) => {
            description_token(&Description::Static(compose_enum_description(
                enum_doc.as_deref(),
                &static_variants,
            )))
        }
        _ => {
            let enum_doc_expr = description_token(enum_doc);
            let variant_exprs = variants.iter().map(|(name, doc)| {
                let doc_expr = description_token(doc);
                quote! { (#name, #doc_expr) }
            });
            quote! {
                ::frieze::__private::compose_enum_description(
                    #enum_doc_expr,
                    &[ #( #variant_exprs ),* ],
                )
            }
        }
    }
}

/// Composes the enum-level description by appending a bullet list of
/// per-variant docs (using each variant's post-`rename_all` name) to
/// the enum-level doc. `frieze::__private::compose_enum_description`
/// does the same at run time; change the two together. Mirrors the
/// rules table for description encoding:
///
/// |              | enum-level doc present | enum-level doc absent |
/// |--------------|-----------------------|-----------------------|
/// | any variant has doc | `<enum doc>\n\n- v: ...` | `- v: ...` |
/// | no variant has doc  | `<enum doc>` (no bullets) | `None` |
///
/// Variants with no doc are omitted from the bullet list (a bare
/// `- name:` row is noise for readers); they still appear in the
/// `enum` array on the OAS side. Multi-line variant docs are
/// continued with a 2-space indent so each bullet stays visually
/// attached to its line.
fn compose_enum_description(
    enum_doc: Option<&str>,
    variants: &[(String, Option<String>)],
) -> Option<String> {
    let bullets: Vec<String> = variants
        .iter()
        .filter_map(|(name, doc)| doc.as_deref().map(|d| (name, d)))
        .map(|(name, doc)| {
            let mut lines = doc.split('\n');
            let first = lines.next().unwrap_or("");
            let mut bullet = format!("- {name}: {first}");
            for cont in lines {
                bullet.push('\n');
                bullet.push_str("  ");
                bullet.push_str(cont);
            }
            bullet
        })
        .collect();

    match (enum_doc, bullets.is_empty()) {
        (Some(doc), false) => Some(format!("{doc}\n\n{}", bullets.join("\n"))),
        (Some(doc), true) => Some(doc.to_string()),
        (None, false) => Some(bullets.join("\n")),
        (None, true) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::parse_doc_attrs;
    use syn::parse_quote;

    #[test]
    fn enum_description_token_is_literal_when_every_doc_is_static() {
        let tokens = enum_description_token(
            &Description::Static(Some("lifecycle".to_string())),
            &[("Active".to_string(), Description::Static(None))],
        );
        assert!(!tokens.to_string().contains("compose_enum_description"));
    }

    #[test]
    fn enum_description_token_composes_at_run_time_for_an_evaluated_variant() {
        let variant = parse_doc_attrs(&[parse_quote!(#[doc = concat!("a", "b")])]);
        let tokens = enum_description_token(
            &Description::Static(None),
            &[("Active".to_string(), variant)],
        );
        let text = tokens.to_string();
        assert!(text.contains(":: frieze :: __private :: compose_enum_description"));
        assert!(text.contains(":: frieze :: __private :: normalize_doc"));
    }

    #[test]
    fn compose_enum_description_top_only() {
        let variants = vec![("Active".to_string(), None), ("Inactive".to_string(), None)];
        assert_eq!(
            compose_enum_description(Some("lifecycle"), &variants),
            Some("lifecycle".to_string())
        );
    }

    #[test]
    fn compose_enum_description_variant_only() {
        let variants = vec![
            ("Active".to_string(), Some("running".to_string())),
            ("Inactive".to_string(), None),
        ];
        assert_eq!(
            compose_enum_description(None, &variants),
            Some("- Active: running".to_string())
        );
    }

    #[test]
    fn compose_enum_description_top_and_variants() {
        let variants = vec![
            ("Active".to_string(), Some("running".to_string())),
            ("Inactive".to_string(), Some("stopped".to_string())),
        ];
        assert_eq!(
            compose_enum_description(Some("lifecycle"), &variants),
            Some("lifecycle\n\n- Active: running\n- Inactive: stopped".to_string())
        );
    }

    #[test]
    fn compose_enum_description_partial_variants_omits_missing_rows() {
        let variants = vec![
            ("Red".to_string(), Some("crimson".to_string())),
            ("Green".to_string(), None),
            ("Blue".to_string(), Some("deep blue".to_string())),
        ];
        assert_eq!(
            compose_enum_description(None, &variants),
            Some("- Red: crimson\n- Blue: deep blue".to_string())
        );
    }

    #[test]
    fn compose_enum_description_indents_multi_line_variant_doc() {
        let variants = vec![("Active".to_string(), Some("running\nright now".to_string()))];
        assert_eq!(
            compose_enum_description(None, &variants),
            Some("- Active: running\n  right now".to_string())
        );
    }

    #[test]
    fn compose_enum_description_none_when_neither_present() {
        let variants = vec![("Active".to_string(), None)];
        assert_eq!(compose_enum_description(None, &variants), None);
    }
}
