//! Turns the component sources into a registry that `cargo incular add` reads.
//!
//! [`Catalog::load`] reads and checks the sources, [`Site::render`] makes
//! every file the registry publishes, and [`Site::write`] or [`http::router`]
//! publishes them. [`Extras`] are the icons and live examples that
//! other programs make.

pub mod api;
pub mod catalog;
pub mod extras;
pub mod highlight;
pub mod http;
mod pages;
pub mod schema;
pub mod site;
mod source;
pub mod theme;
pub mod usage;

pub use catalog::{Catalog, CatalogError};
pub use extras::{Extras, Icons, IconsError};
pub use site::{Site, SiteError};
