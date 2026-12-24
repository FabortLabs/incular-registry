//! Turns the component sources into a registry that `cargo incular add` reads.
//!
//! [`Catalog::load`] reads and checks the sources, [`Site::render`] makes
//! every file the registry publishes, and [`Site::write`] or [`http::router`]
//! publishes them.

pub mod catalog;
pub mod http;
mod pages;
pub mod schema;
pub mod site;
mod source;

pub use catalog::{Catalog, CatalogError};
pub use site::{Site, SiteError};
