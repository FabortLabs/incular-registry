//! Turns the component sources into a registry that `cargo incular add` reads.
//!
//! [`Catalog::load`] reads and checks the sources, [`Site::render`] makes
//! every file the registry publishes, and [`Site::write`] or [`http::router`]
//! publishes them. [`Icons`] are the icon libraries that `import-icons` adds.

pub mod catalog;
pub mod http;
pub mod icons;
mod pages;
pub mod schema;
pub mod site;
mod source;

pub use catalog::{Catalog, CatalogError};
pub use icons::{Icons, IconsError};
pub use site::{Site, SiteError};
