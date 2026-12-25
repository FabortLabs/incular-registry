//! Turns SVG icon libraries into drawings that `cargo incular add` writes as
//! Rust, and the registry's pages show.
//!
//! [`source`] reads the libraries, [`import`] makes a drawing of an icon and
//! checks that it looks the same, and [`publish`] writes the registry's files.

pub mod compare;
pub mod convert;
mod effect;
pub mod icon;
pub mod import;
pub mod number;
pub mod path;
pub mod preview;
pub mod publish;
pub mod source;
pub mod svg;
