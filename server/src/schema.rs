//! The JSON the registry publishes and `cargo incular` reads.
//!
//! `v1/index.json` holds an [`Index`] and `v1/items/<name>.json` an [`Item`].
//! Clients ignore fields they do not know, so adding one keeps the version;
//! any other change needs a new [`VERSION`].

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The version of this format, in every document and in the path.
pub const VERSION: u32 = 1;

/// Everything in the registry, without the sources.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Index {
    pub schema: u32,
    /// The collections items are grouped in.
    #[serde(default)]
    pub groups: Vec<Group>,
    pub items: Vec<Summary>,
}

/// Items that belong together, such as those ported from one library. Their
/// names start with the group's: `magicui/marquee`.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Group {
    pub name: String,
    pub title: String,
    pub description: String,
}

/// What a listing or search needs to know about an item.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Summary {
    pub name: String,
    pub title: String,
    pub description: String,
    pub kind: Kind,
}

/// Whether people add an item for itself or other items bring it in.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Something to show in an app.
    Component,
    /// Shared code that components are built on.
    Foundation,
}

/// One item with everything needed to add it to an app.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Item {
    pub schema: u32,
    #[serde(flatten)]
    pub summary: Summary,
    /// The Incular versions the item works with, as a Cargo requirement.
    pub incular: String,
    /// Items this one uses, by name. Not transitive.
    pub requires: Vec<String>,
    /// Crates this item uses besides Incular, with Cargo requirements.
    pub dependencies: BTreeMap<String, String>,
    pub files: Vec<File>,
    /// An example that uses the item, as Rust source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<String>,
    /// More examples, of one variant or option each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub examples: Vec<Example>,
}

/// An example of one thing an item can do.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Example {
    pub name: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Rust source with its imports.
    pub code: String,
}

/// A source file of an item.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct File {
    /// Where the file goes, relative to the app's component directory.
    pub path: String,
    /// The SHA-256 digest of `content`, in lowercase hexadecimal.
    pub sha256: String,
    pub content: String,
}
