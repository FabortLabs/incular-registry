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
    assert_eq!(
        item.usage.as_deref(),
        Some(
            "use crate::ui::card_list::CardList;\nuse incular::prelude::*;\n\npub fn preview() -> \
             Widget {\n    // <example> & more\n    CardList::new(3).into()\n}\n"
        )
    );
    assert_eq!(list.previews, [b"light".to_vec(), b"dark".to_vec()]);

    let [long] = item.examples.as_slice() else {
        panic!("one more example");
    };
    assert_eq!((&*long.name, &*long.title), ("long", "Long list"));
    assert_eq!(long.description, "It [`scrolls`], with a bar beside it.");
    assert_eq!(
        long.code,
        "use crate::ui::{card_list::CardList, theme::Theme};\nuse incular::prelude::*;\n\n/// Many \
         of them.\nconst MANY: usize = 99;\n\npub fn long() -> Widget {\n    \
         CardList::new(MANY).theme(Theme).into()\n}\n"
    );
    assert_eq!(
        list.examples,
        [[b"long light".to_vec(), b"long dark".to_vec()]]
    );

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
fn examples_need_a_title_and_a_main_one() {
    for (examples, problem) in [
        ("pub fn preview() {}\npub fn other() {}\n", "`other`"),
        ("/// Other\npub fn other() {}\n", "pub fn preview()"),
        ("pub fn", "Rust"),
    ] {
        let error = Package::new()
            .write("src/previews/card_list.rs", examples)
            .error();
        let source = std::error::Error::source(&error).expect("what is wrong with the file");
        assert!(source.to_string().contains(problem), "{source}");
    }
}

#[test]
fn an_example_that_opens_has_images_of_both() {
    let catalog = Package::new()
        .write("previews/card_list.preview-light.png", "closed light")
        .write("previews/card_list.preview-dark.png", "closed dark")
        .catalog();
    assert_eq!(catalog.entries[0].previews[0], b"light");
    assert_eq!(catalog.entries[0].closed[1], b"closed dark");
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
        (
            theme("//! Colors.\nuse super::gone::X;\n"),
            "theme uses gone",
        ),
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
            "no mod.rs declares card_list",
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
fn the_icons_of_the_examples_are_left_out() {
    let icons = Package::new()
        .write("src/ui/icons/mod.rs", "pub mod lucide;\n")
        .write("src/ui/icons/lucide.rs", "pub const HOUSE: u8 = 1;\n");
    let catalog = icons.catalog();
    assert!(catalog.groups.is_empty());
    assert!(
        catalog
            .entries
            .iter()
            .all(|entry| !entry.item.summary.name.contains("icons"))
    );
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

fn grouped() -> Package {
    Package::new()
        .write(
            "src/ui/kit/mod.rs",
            "//! The kit\n//!\n//! Ported from\n//! a library.\n\npub mod base;\npub mod chip;\n",
        )
        .write("src/ui/kit/base.rs", "//! Shared.\n")
        .write(
            "src/ui/kit/chip.rs",
            "//! A chip.\n\nuse super::{super::theme::Theme, base};\n",
        )
        .write("src/previews/kit/mod.rs", "previews![\"kit/\"; chip];\n")
        .write(
            "src/previews/kit/chip.rs",
            "pub fn preview() -> Widget {}\n",
        )
        .write("previews/kit/chip-light.png", "light")
        .write("previews/kit/chip-dark.png", "dark")
}

#[test]
fn a_directory_is_a_group() {
    let catalog = grouped().catalog();
    let group = &catalog.groups[0];
    assert_eq!((&*group.name, &*group.title), ("kit", "The kit"));
    assert_eq!(group.description, "Ported from a library.");
    let names: Vec<&str> = catalog
        .entries
        .iter()
        .map(|entry| entry.item.summary.name.as_str())
        .collect();
    assert_eq!(names, ["card_list", "theme", "kit/base", "kit/chip"]);
    let chip = &catalog.entries[3].item;
    assert_eq!(chip.summary.title, "Chip");
    assert_eq!(chip.requires, ["kit/base", "theme"]);
    assert_eq!(chip.files[0].path, "kit/chip.rs");
}

#[test]
fn items_use_other_groups() {
    let catalog = grouped()
        .write(
            "src/ui/more/mod.rs",
            "//! More\n//!\n//! Ported.\n\npub mod pill;\n",
        )
        .write(
            "src/ui/more/pill.rs",
            "//! A pill.\n\nuse super::super::{kit::{base::Base, chip}, theme::Theme};\n",
        )
        .catalog();
    let pill = catalog
        .entries
        .iter()
        .find(|entry| entry.item.summary.name == "more/pill");
    assert_eq!(
        pill.map(|pill| pill.item.requires.clone()),
        Some(["kit/base", "kit/chip", "theme"].map(String::from).into())
    );
}

#[test]
fn a_group_says_what_it_is_and_stays_inside() {
    let undocumented = grouped().write("src/ui/kit/mod.rs", "pub mod base;\npub mod chip;\n");
    assert!(matches!(undocumented.error(), CatalogError::Group(name) if name == "kit"));
    let outside = grouped().write(
        "src/ui/kit/chip.rs",
        "//! A chip.\n\nuse super::super::super::main;\n",
    );
    assert!(matches!(outside.error(), CatalogError::Source { .. }));
}
