//! A small component package on disk, to break in different ways.

use incular_registry::{Catalog, CatalogError};
use std::{fs, path::Path};
use tempfile::TempDir;

/// A main example, and one with a helper and an import of its own.
pub const EXAMPLES: &str = r"use crate::ui::{card_list::CardList, theme::Theme};
use incular::prelude::*;

/// Many of them.
const MANY: usize = 99;

pub fn preview() -> Widget {
    // <example> & more
    CardList::new(3).into()
}

/// Long list
///
/// It [`scrolls`], with a bar
/// beside it.
pub fn long() -> Widget {
    CardList::new(MANY).theme(Theme).into()
}
";

pub struct Package(TempDir);

impl Package {
    /// A foundation, and a component that uses it and one crate.
    pub fn new() -> Self {
        let package = Self(TempDir::new().expect("a temporary directory"));
        package
            .write(
                "Cargo.toml",
                "[dependencies]\n\
                 incular = { version = \"0.1.6\", features = [\"desktop\"] }\n\
                 some-crate = \"2.1\"\n\
                 local = { path = \"../local\" }\n",
            )
            .write(
                "src/ui/mod.rs",
                "#![allow(dead_code)]\n\npub mod card_list;\npub mod theme;\n",
            )
            .write("src/ui/theme.rs", "//! Colors.\n\npub struct Theme;\n")
            .write(
                "src/ui/card_list.rs",
                "//! A list of cards,\n//! one per row.\n//!\n//! More detail.\n\n\
                 use super::theme::Theme;\nuse incular::prelude::*;\n\
                 use some_crate::Thing;\nuse std::rc::Rc;\n",
            )
            .write("src/previews/mod.rs", "pub mod card_list;\n")
            .write("src/previews/card_list.rs", EXAMPLES)
            .write("previews/card_list-light.png", "light")
            .write("previews/card_list-dark.png", "dark")
            .write("previews/card_list.long-light.png", "long light")
            .write("previews/card_list.long-dark.png", "long dark")
    }

    pub fn write(self, path: &str, content: &str) -> Self {
        let path = self.path().join(path);
        fs::create_dir_all(path.parent().expect("a file has a parent"))
            .and_then(|()| fs::write(&path, content))
            .expect("the file is written");
        self
    }

    pub fn remove(self, path: &str) -> Self {
        fs::remove_file(self.path().join(path)).expect("the file is removed");
        self
    }

    pub fn path(&self) -> &Path {
        self.0.path()
    }

    pub fn catalog(&self) -> Catalog {
        Catalog::load(self.path()).expect("the package can be published")
    }

    pub fn error(&self) -> CatalogError {
        Catalog::load(self.path()).expect_err("the package cannot be published")
    }
}
