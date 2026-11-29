//! Keeps the root `README.md` § Getting started in sync with the
//! reference example under `examples/basic/`.
//!
//! The README's code blocks are not compiled by anything, so each one
//! is pinned as a verbatim excerpt of an example file instead: a block
//! opens with a comment line naming that file (`// src/lib.rs`,
//! `# openapi/partial.yaml`, ...) relative to `examples/basic/`, and
//! the rest of the block must appear in that file as-is. The example
//! itself is kept honest by the `--check` end-to-end test in
//! `generate/generation.rs`, so together the two tests pin the README
//! to what the CLI actually builds. `console` blocks show commands, not
//! files, and are exempt.

use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

/// The body of the `## Getting started` section, up to the next
/// second-level heading.
fn getting_started(readme: &str) -> &str {
    let start = readme
        .find("\n## Getting started\n")
        .expect("README.md must have a `## Getting started` section");
    let body = &readme[start + 1..];
    let end = body[1..].find("\n## ").map_or(body.len(), |i| i + 2);
    &body[..end]
}

/// A fenced code block: its info string and its lines.
struct Block<'a> {
    lang: &'a str,
    lines: Vec<&'a str>,
}

fn code_blocks(section: &str) -> Vec<Block<'_>> {
    let mut blocks = Vec::new();
    let mut lines = section.lines();
    while let Some(line) = lines.next() {
        let Some(lang) = line.strip_prefix("```") else {
            continue;
        };
        let body = lines.by_ref().take_while(|l| *l != "```").collect();
        blocks.push(Block {
            lang: lang.trim(),
            lines: body,
        });
    }
    blocks
}

/// The example file a block is excerpted from, read off its first
/// line.
fn source_marker<'a>(block: &Block<'a>) -> Option<&'a str> {
    let first = block.lines.first()?;
    first
        .strip_prefix("// ")
        .or_else(|| first.strip_prefix("# "))
        .map(str::trim)
}

#[test]
fn getting_started_blocks_are_verbatim_excerpts_of_the_example() {
    let root = repo_root();
    let readme = read(&root.join("README.md"));
    let blocks = code_blocks(getting_started(&readme));
    let excerpts: Vec<_> = blocks.iter().filter(|b| b.lang != "console").collect();
    assert!(
        !excerpts.is_empty(),
        "Getting started should show the example's files"
    );

    for block in excerpts {
        let marker = source_marker(block).unwrap_or_else(|| {
            panic!(
                "a `{}` block in Getting started must open with a comment \
                 naming its file under examples/basic/, got:\n{}",
                block.lang,
                block.lines.join("\n")
            )
        });
        let file = root.join("examples/basic").join(marker);
        let source = read(&file);
        let mut excerpt = block.lines[1..].join("\n");
        excerpt.push('\n');
        assert!(
            source.contains(&excerpt),
            "this Getting started block is not a verbatim excerpt of {}:\n{excerpt}",
            file.display()
        );
    }
}

#[test]
fn getting_started_links_to_the_example() {
    let readme = read(&repo_root().join("README.md"));
    assert!(
        getting_started(&readme).contains("](examples/basic/)"),
        "Getting started should link to examples/basic/"
    );
}
