//! What a component's source offers, for the reference on its page.

use crate::source::{SourceError, paragraphs};
use syn::{Attribute, Block, Item, ItemFn, Signature, Visibility};

/// A public type or function.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Offer {
    pub name: String,
    pub description: String,
    pub parts: Vec<Part>,
}

/// A method of a type, a field of a struct, or a variant of an enum.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Part {
    /// As in the source, without the body.
    pub code: String,
    pub description: String,
}

/// The public types with their public parts, then the public functions.
///
/// # Errors
///
/// Fails when the text is not Rust.
pub fn offers(text: &str) -> Result<Vec<Offer>, SourceError> {
    let file = syn::parse_file(text)?;
    let mut types = Vec::new();
    let mut functions = Vec::new();
    for item in &file.items {
        match item {
            Item::Struct(item) if public(&item.vis) => {
                let fields = item.fields.iter().filter(|field| public(&field.vis));
                types.push(Offer {
                    name: item.ident.to_string(),
                    description: described(&item.attrs),
                    parts: fields
                        .filter_map(|field| {
                            let kind = kind(&field.ty);
                            Some(Part {
                                code: format!("{}: {kind}", field.ident.as_ref()?),
                                description: described(&field.attrs),
                            })
                        })
                        .collect(),
                });
            }
            Item::Enum(item) if public(&item.vis) => types.push(Offer {
                name: item.ident.to_string(),
                description: described(&item.attrs),
                parts: item.variants.iter().map(variant).collect(),
            }),
            Item::Fn(item) if public(&item.vis) => functions.push(Offer {
                name: item.sig.ident.to_string(),
                description: described(&item.attrs),
                parts: vec![Part {
                    code: signature(&item.sig),
                    description: String::new(),
                }],
            }),
            _ => {}
        }
    }
    for item in &file.items {
        let Item::Impl(block) = item else { continue };
        let syn::Type::Path(of) = &*block.self_ty else {
            continue;
        };
        let name = of.path.segments.last().map(|last| last.ident.to_string());
        let Some(offer) = types
            .iter_mut()
            .find(|offer| Some(&offer.name) == name.as_ref())
        else {
            continue;
        };
        if block.trait_.is_some() {
            continue;
        }
        for member in &block.items {
            if let syn::ImplItem::Fn(method) = member
                && public(&method.vis)
            {
                offer.parts.push(Part {
                    code: signature(&method.sig),
                    description: described(&method.attrs),
                });
            }
        }
    }
    types.extend(functions);
    Ok(types)
}

fn variant(variant: &syn::Variant) -> Part {
    let default = variant
        .attrs
        .iter()
        .any(|attribute| attribute.path().is_ident("default"));
    let mut fields = variant.fields.iter().map(|field| kind(&field.ty));
    let code = fields.next().map_or_else(
        || variant.ident.to_string(),
        |first| {
            let fields: Vec<String> = std::iter::once(first).chain(fields).collect();
            format!("{}({})", variant.ident, fields.join(", "))
        },
    );
    let mut description = described(&variant.attrs);
    if default {
        let space = if description.is_empty() { "" } else { " " };
        description = format!("The default.{space}{description}");
    }
    Part { code, description }
}

const fn public(visibility: &Visibility) -> bool {
    matches!(visibility, Visibility::Public(_))
}

fn described(attributes: &[Attribute]) -> String {
    paragraphs(attributes)
        .into_iter()
        .next()
        .unwrap_or_default()
}

/// `fn variant(mut self, variant: ButtonVariant) -> Self`, over several lines
/// when it is long.
fn signature(signature: &Signature) -> String {
    let mut signature = signature.clone();
    // Whether it changes its own copy is no one else's business.
    if let Some(syn::FnArg::Receiver(receiver)) = signature.inputs.first_mut()
        && receiver.reference.is_none()
    {
        receiver.mutability = None;
    }
    let text = unparsed(Item::Fn(ItemFn {
        attrs: Vec::new(),
        vis: Visibility::Inherited,
        sig: signature,
        block: Box::new(Block {
            brace_token: syn::token::Brace::default(),
            stmts: Vec::new(),
        }),
    }));
    text.trim_end().trim_end_matches("{}").trim_end().to_owned()
}

fn kind(kind: &syn::Type) -> String {
    let item: Item = syn::parse_quote!(type T = #kind;);
    let text = unparsed(item);
    let text = text.trim_end().trim_end_matches(';');
    text.strip_prefix("type T = ").unwrap_or(text).to_owned()
}

fn unparsed(item: Item) -> String {
    prettyplease::unparse(&syn::File {
        shebang: None,
        attrs: Vec::new(),
        items: vec![item],
    })
}
