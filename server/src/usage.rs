//! The examples in a file of `previews`, each with only the code it needs.

use crate::{
    schema::Example,
    source::{SourceError, paragraphs},
};
use proc_macro2::{TokenStream, TokenTree};
use std::collections::BTreeSet;
use syn::{Item, UseTree, Visibility, spanned::Spanned};

/// The function with the example that stands for the component.
pub const MAIN: &str = "preview";

/// The examples of a component.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Usage {
    /// The source of the main one.
    pub main: String,
    pub examples: Vec<Example>,
}

impl Usage {
    /// Reads the public functions of a file. Besides [`MAIN`], each has a
    /// title and maybe a description as its documentation.
    ///
    /// # Errors
    ///
    /// Fails when the text is not Rust, has no main example, or has one without
    /// a title.
    pub fn parse(text: &str) -> Result<Self, SourceError> {
        let file = syn::parse_file(text)?;
        let mut main = None;
        let mut examples = Vec::new();
        for item in &file.items {
            let Item::Fn(function) = item else { continue };
            if !matches!(function.vis, Visibility::Public(_)) {
                continue;
            }
            let name = function.sig.ident.to_string();
            let code = excerpt(text, &file.items, &name);
            if name == MAIN {
                main = Some(code);
                continue;
            }
            let mut documentation = paragraphs(&function.attrs).into_iter();
            let title = documentation
                .next()
                .ok_or_else(|| SourceError::Untitled(name.clone()))?;
            examples.push(Example {
                name,
                title,
                description: documentation.collect::<Vec<_>>().join(" "),
                code,
            });
        }
        let main = main.ok_or(SourceError::NoMain)?;
        Ok(Self { main, examples })
    }
}

/// The function `name`, with the imports and the other items it uses.
fn excerpt(text: &str, items: &[Item], name: &str) -> String {
    let mut wanted = BTreeSet::from([name.to_owned()]);
    // What an item uses may use more.
    loop {
        let before = wanted.len();
        for item in items {
            if named(item).is_some_and(|name| wanted.contains(&name)) {
                identifiers(quoted(item), &mut wanted);
            }
        }
        if wanted.len() == before {
            break;
        }
    }
    let uses: Vec<Item> = items
        .iter()
        .filter_map(|item| {
            let Item::Use(import) = item else { return None };
            let mut import = import.clone();
            import.tree = used(&import.tree, &wanted)?;
            Some(Item::Use(import))
        })
        .collect();
    let mut parts = Vec::new();
    if !uses.is_empty() {
        let imports = syn::File {
            shebang: None,
            attrs: Vec::new(),
            items: uses,
        };
        parts.push(prettyplease::unparse(&imports).trim_end().to_owned());
    }
    for item in items {
        let kept = named(item).is_some_and(|name| wanted.contains(&name));
        if kept && let Some(source) = text.get(item.span().byte_range()) {
            // Its documentation is beside the example already.
            let source = if named(item).as_deref() == Some(name) {
                undocumented(source)
            } else {
                source.to_owned()
            };
            parts.push(source);
        }
    }
    parts.join("\n\n") + "\n"
}

fn undocumented(source: &str) -> String {
    let lines = source.lines();
    let code = lines.skip_while(|line| line.trim_start().starts_with("///"));
    code.collect::<Vec<_>>().join("\n")
}

/// What other code calls an item, or for an `impl` the type it is of.
fn named(item: &Item) -> Option<String> {
    let name = match item {
        Item::Const(item) => &item.ident,
        Item::Enum(item) => &item.ident,
        Item::Fn(item) => &item.sig.ident,
        Item::Static(item) => &item.ident,
        Item::Struct(item) => &item.ident,
        Item::Trait(item) => &item.ident,
        Item::Type(item) => &item.ident,
        Item::Impl(item) => {
            let syn::Type::Path(of) = &*item.self_ty else {
                return None;
            };
            &of.path.segments.last()?.ident
        }
        _ => return None,
    };
    Some(name.to_string())
}

fn quoted(item: &Item) -> TokenStream {
    use quote::ToTokens as _;
    item.to_token_stream()
}

fn identifiers(tokens: TokenStream, names: &mut BTreeSet<String>) {
    for token in tokens {
        match token {
            TokenTree::Ident(name) => {
                names.insert(name.to_string());
            }
            TokenTree::Group(group) => identifiers(group.stream(), names),
            TokenTree::Punct(_) | TokenTree::Literal(_) => {}
        }
    }
}

/// The part of an import that brings in one of `names`. Globs stay.
fn used(tree: &UseTree, names: &BTreeSet<String>) -> Option<UseTree> {
    match tree {
        UseTree::Path(path) => {
            let mut path = path.clone();
            path.tree = Box::new(used(&path.tree, names)?);
            Some(UseTree::Path(path))
        }
        UseTree::Name(name) => names
            .contains(&name.ident.to_string())
            .then(|| tree.clone()),
        UseTree::Rename(rename) => {
            let name = rename.rename.to_string();
            (name == "_" || names.contains(&name)).then(|| tree.clone())
        }
        UseTree::Glob(_) => Some(tree.clone()),
        UseTree::Group(group) => {
            let kept: Vec<UseTree> = group
                .items
                .iter()
                .filter_map(|tree| used(tree, names))
                .collect();
            match kept.as_slice() {
                [] => None,
                [only] => Some(only.clone()),
                _ => Some(UseTree::Group(syn::UseGroup {
                    brace_token: group.brace_token,
                    items: kept.into_iter().collect(),
                })),
            }
        }
    }
}
