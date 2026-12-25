//! What a component's source says about itself.

use std::collections::BTreeSet;
use syn::{
    Attribute, Expr, ExprLit, Lit, Meta, UseTree,
    visit::{self, Visit},
};
use thiserror::Error;

/// The facts read from one source file.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Source {
    /// The first paragraph of the module documentation, on one line.
    pub summary: String,
    /// The items it uses, by name.
    pub items: BTreeSet<String>,
    /// The external crates it uses, standard library excluded.
    pub crates: BTreeSet<String>,
}

#[derive(Debug, Error)]
pub enum SourceError {
    #[error("it is not valid Rust")]
    Syntax(#[from] syn::Error),
    #[error("it needs module documentation (`//!`) that says what it is")]
    Undocumented,
    #[error("it uses `crate::{0}`; use `super::`, since an app can keep components anywhere")]
    AbsolutePath(String),
    #[error("it uses `{0}`, which is outside the components")]
    Outside(String),
    #[error("the example `{0}` needs documentation (`///`) that starts with its title")]
    Untitled(String),
    #[error("it needs `pub fn preview() -> Widget`")]
    NoMain,
}

/// Crates every program can use without declaring them.
const BUILT_IN: [&str; 3] = ["alloc", "core", "std"];

impl Source {
    /// Reads the source of an item in `group`, if it is in one. `groups` has
    /// the names of all of them.
    pub fn parse(
        text: &str,
        group: Option<&str>,
        groups: &BTreeSet<&str>,
    ) -> Result<Self, SourceError> {
        let file = syn::parse_file(text)?;
        let summary = summary(&file.attrs);
        if summary.is_empty() {
            return Err(SourceError::Undocumented);
        }
        let mut paths = Paths::default();
        paths.visit_file(&file);
        let mut source = Self {
            summary,
            ..Self::default()
        };
        for path in paths.0 {
            let up = path.iter().take_while(|name| *name == "super").count();
            let name = path.get(up);
            match (up, group, name) {
                (0, _, Some(first)) if first == "crate" => {
                    return Err(SourceError::AbsolutePath(path[1..].join("::")));
                }
                (1, None, Some(name)) | (2, Some(_), Some(name)) => {
                    let other = path.get(up + 1).filter(|_| groups.contains(name.as_str()));
                    source.items.insert(
                        other.map_or_else(|| name.clone(), |item| format!("{name}/{item}")),
                    );
                }
                (1, Some(group), Some(name)) => {
                    source.items.insert(format!("{group}/{name}"));
                }
                (0, _, _) | (1 | 2, _, None) => {}
                _ => return Err(SourceError::Outside(path.join("::"))),
            }
        }
        source.crates = paths.1;
        Ok(source)
    }
}

fn summary(attributes: &[Attribute]) -> String {
    paragraphs(attributes)
        .into_iter()
        .next()
        .unwrap_or_default()
}

/// The paragraphs of a documentation comment, each on one line.
pub fn paragraphs(attributes: &[Attribute]) -> Vec<String> {
    let lines: Vec<String> = attributes
        .iter()
        .filter_map(|attribute| {
            let Meta::NameValue(meta) = &attribute.meta else {
                return None;
            };
            let Expr::Lit(ExprLit {
                lit: Lit::Str(line),
                ..
            }) = &meta.value
            else {
                return None;
            };
            meta.path
                .is_ident("doc")
                .then(|| line.value().trim().to_owned())
        })
        .collect();
    lines
        .split(String::is_empty)
        .filter(|paragraph| !paragraph.is_empty())
        .map(|paragraph| paragraph.join(" "))
        .collect()
}

/// Every path in the file, and the crates its imports name.
#[derive(Default)]
struct Paths(Vec<Vec<String>>, BTreeSet<String>);

/// The paths a `use` tree imports; a glob adds no name.
fn imports(tree: &UseTree) -> Vec<Vec<String>> {
    match tree {
        UseTree::Path(path) => imports(&path.tree)
            .into_iter()
            .map(|mut rest| {
                rest.insert(0, path.ident.to_string());
                rest
            })
            .collect(),
        UseTree::Name(name) => vec![vec![name.ident.to_string()]],
        UseTree::Rename(rename) => vec![vec![rename.ident.to_string()]],
        UseTree::Glob(_) => vec![Vec::new()],
        UseTree::Group(group) => group.items.iter().flat_map(imports).collect(),
    }
}

impl<'ast> Visit<'ast> for Paths {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        for path in imports(&item.tree) {
            let first = path.first().map_or("", String::as_str);
            let relative = ["crate", "self", "super"].contains(&first);
            if path.len() > 1 && !relative && !BUILT_IN.contains(&first) {
                self.1.insert(first.to_owned());
            }
            self.0.push(path);
        }
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let segments = path.segments.iter();
        self.0
            .push(segments.map(|segment| segment.ident.to_string()).collect());
        visit::visit_path(self, path);
    }

    // `super` means this file inside an inline module, so the paths there say
    // nothing about siblings.
    fn visit_item_mod(&mut self, _: &'ast syn::ItemMod) {}
}
