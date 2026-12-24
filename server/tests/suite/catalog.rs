//! What an item says about itself, and what cannot be published.

use crate::package::Package;
use incular_registry::{CatalogError, catalog::sha256, schema::Kind};

#[test]
fn an_item_is_described_by_its_source() {
    let catalog = Package::new().catalog();
    let [list, theme] = catalog.entries.as_slice() else {
        panic!("two items, sorted by name");
    };
    let item = &list.item;
    assert_eq!(item.summary.name, "card_list");
    assert_eq!(item.summary.title, "Card list");
    assert_eq!(item.summary.description, "A list of cards, one per row.");
    assert_eq!(item.summary.kind, Kind::Component);
    assert_eq!(item.incular, "0.1.6");
    assert_eq!(item.requires, ["theme"]);
    let dependencies: Vec<_> = item.dependencies.iter().collect();
    assert_eq!(dependencies, [(&"some-crate".into(), &"2.1".into())]);
    assert_eq!(item.files[0].path, "card_list.rs");
    assert_eq!(
        item.files[0].sha256,
        sha256(item.files[0].content.as_bytes())
    );
    assert_eq!(item.usage.as_deref(), Some("// <example> & more\n"));
    assert_eq!(list.previews, [b"light".to_vec(), b"dark".to_vec()]);

    assert_eq!(theme.item.summary.kind, Kind::Foundation);
    assert!(theme.item.requires.is_empty());
    assert!(theme.previews.is_empty());
}

#[test]
fn a_digest_does_not_depend_on_line_endings() {
    let unix = Package::new().catalog();
    let windows = Package::new()
        .write(
            "src/ui/theme.rs",
            "//! Colors.\r\n\r\npub struct Theme;\r\n",
        )
        .catalog();
    assert_eq!(unix.entries[1].item.files, windows.entries[1].item.files);
}

#[test]
fn a_known_digest() {
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn siblings_are_found_in_every_kind_of_path() {
    let source = "//! Uses everything.\n\
                  use super::{theme::{Theme as T}, card_list};\n\
                  fn f() { super::icon::draw(); }\n\
                  mod inner { use super::T; }\n";
    let catalog = Package::new()
        .write("src/ui/all.rs", source)
        .write("src/ui/icon.rs", "//! Icons.\n")
        .write(
            "src/ui/mod.rs",
            "pub mod all;\npub mod card_list;\npub mod icon;\npub mod theme;\n",
        )
        .catalog();
    assert_eq!(
        catalog.entries[0].item.requires,
        ["card_list", "icon", "theme"]
    );
}

#[test]
fn a_component_needs_both_preview_images() {
    let error = Package::new().remove("previews/card_list-dark.png").error();
    let CatalogError::Read { path, .. } = error else {
        panic!("{error:?}");
    };
    assert!(path.ends_with("previews/card_list-dark.png"));
}

#[test]
fn mistakes_are_named() {
    let theme = |source| Package::new().write("src/ui/theme.rs", source).error();
    let cases = [
        (theme("//! Colors.\nuse super::gone::X;\n"), "super::gone"),
        (theme("//! Colors.\nuse serde::X;\n"), "serde"),
        (theme("//! Colors.\nuse local::X;\n"), "local"),
        (
            Package::new().remove("src/ui/card_list.rs").error(),
            "preview of card_list",
        ),
        (
            Package::new()
                .write("src/ui/mod.rs", "// pub mod theme;\n")
                .error(),
            "does not declare",
        ),
        (
            Package::new()
                .write("src/ui/BadName.rs", "//! X.\n")
                .error(),
            "BadName",
        ),
        (
            Package::new()
                .write("Cargo.toml", "[dependencies]\n")
                .error(),
            "incular",
        ),
        (
            Package::new()
                .write("Cargo.toml", "[dependencies]\nincular = \"latest\"\n")
                .error(),
            "version requirement for incular",
        ),
        (
            Package::new().write("Cargo.toml", "dependencies").error(),
            "cannot understand",
        ),
    ];
    for (error, expected) in cases {
        let message = error.to_string();
        assert!(message.contains(expected), "{message:?} names {expected:?}");
    }
}

#[test]
fn sources_must_be_documented_portable_rust() {
    for (source, expected) in [
        ("fn", "not valid Rust"),
        ("// Colors.\n", "module documentation"),
        ("//! Colors.\nuse crate::ui::icon;\n", "crate::ui"),
        ("//! Colors.\nfn f() { crate::log(); }\n", "crate::log"),
    ] {
        let error = Package::new().write("src/ui/theme.rs", source).error();
        let CatalogError::Source { source, .. } = error else {
            panic!("{error:?}");
        };
        let message = source.to_string();
        assert!(message.contains(expected), "{message:?} says {expected:?}");
    }
}
