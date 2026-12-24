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
    /// The sibling modules it uses through `super::`.
    pub siblings: BTreeSet<String>,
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
}

/// Crates every program can use without declaring them.
const BUILT_IN: [&str; 3] = ["alloc", "core", "std"];

impl Source {
    pub fn parse(text: &str) -> Result<Self, SourceError> {
        let file = syn::parse_file(text)?;
        let summary = summary(&file.attrs);
        if summary.is_empty() {
            return Err(SourceError::Undocumented);
        }
        let mut paths = Paths::default();
        paths.visit_file(&file);
        if let Some(path) = paths.absolute {
            return Err(SourceError::AbsolutePath(path));
        }
        Ok(Self {
            summary,
            siblings: paths.siblings,
            crates: paths.crates,
        })
    }
}

fn summary(attributes: &[Attribute]) -> String {
    let lines = attributes.iter().filter_map(|attribute| {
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
    });
    let paragraph: Vec<String> = lines.take_while(|line| !line.is_empty()).collect();
    paragraph.join(" ")
}

#[derive(Default)]
struct Paths {
    siblings: BTreeSet<String>,
    crates: BTreeSet<String>,
    absolute: Option<String>,
}

impl Paths {
    /// Records the first two segments of a path.
    fn record(&mut self, first: &str, second: Option<&str>) {
        match (first, second) {
            ("super", Some(sibling)) => {
                self.siblings.insert(sibling.to_owned());
            }
            ("crate", second) => {
                let path = second.unwrap_or_default().to_owned();
                self.absolute.get_or_insert(path);
            }
            _ => {}
        }
    }

    fn record_use(&mut self, tree: &UseTree) {
        match tree {
            UseTree::Path(path) => {
                let first = path.ident.to_string();
                for second in heads(&path.tree) {
                    self.record(&first, second.as_deref());
                }
                let relative = ["crate", "self", "super"].contains(&first.as_str());
                if !relative && !BUILT_IN.contains(&first.as_str()) {
                    self.crates.insert(first);
                }
            }
            UseTree::Group(group) => group.items.iter().for_each(|tree| self.record_use(tree)),
            UseTree::Name(_) | UseTree::Rename(_) | UseTree::Glob(_) => {}
        }
    }
}

/// The first names under a `use` tree; `None` for a glob.
fn heads(tree: &UseTree) -> Vec<Option<String>> {
    match tree {
        UseTree::Path(path) => vec![Some(path.ident.to_string())],
        UseTree::Name(name) => vec![Some(name.ident.to_string())],
        UseTree::Rename(rename) => vec![Some(rename.ident.to_string())],
        UseTree::Glob(_) => vec![None],
        UseTree::Group(group) => group.items.iter().flat_map(heads).collect(),
    }
}

impl<'ast> Visit<'ast> for Paths {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.record_use(&item.tree);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let mut segments = path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string());
        if let Some(first) = segments.next() {
            self.record(&first, segments.next().as_deref());
        }
        visit::visit_path(self, path);
    }

    // `super` means this file inside an inline module, so the paths there say
    // nothing about siblings.
    fn visit_item_mod(&mut self, _: &'ast syn::ItemMod) {}
}
