//! A library as the registry has it.

use incular_registry_icons::{
    publish::{PublishError, Published, constant, publish},
    source::{Chosen, Library, SourceError, Sources},
};
use std::{collections::BTreeMap, path::Path};

const SQUARE: &str = "<path d='M2 2h4v12H2z'/>";

fn library(icons: &str, rest: &str) -> Library {
    let text = format!(
        "{{\"prefix\": \"test\", \"info\": {{\"name\": \"Test Icons\", \"author\": {{\"name\": \
         \"Ada\"}}, \"license\": {{\"title\": \"MIT\", \"spdx\": \"MIT\", \"url\": \
         \"https://example.com\"}}}}, \"icons\": {{{icons}}}{rest}}}"
    );
    Library::parse("test", &text).expect("a library")
}

fn chosen() -> Chosen {
    Chosen {
        name: "test".into(),
        maker: "Ada".into(),
        category: "UI icons".into(),
    }
}

fn published(library: &Library) -> Result<Published, PublishError> {
    publish(&chosen(), library, &BTreeMap::new(), None)
}

#[test]
fn a_library_has_its_icons_and_other_names() {
    let library = library(
        &format!(
            "\"left\": {{\"body\": \"{SQUARE}\"}}, \"old\": {{\"body\": \"{SQUARE}\", \"hidden\": \
             true}}, \"empty\": {{\"body\": \"\"}}"
        ),
        ", \"aliases\": {\"west\": {\"parent\": \"left\"}, \"right\": {\"parent\": \"left\", \
         \"hFlip\": true}, \"none\": {\"parent\": \"empty\"}}, \"width\": 16, \"height\": 16",
    );
    let published = published(&library).expect("it can be published");
    assert_eq!(published.set.icons, ["left", "right"]);
    assert_eq!(published.set.summary.count, 2);
    assert_eq!(published.blank, ["empty"]);
    assert_eq!(
        published.set.aliases,
        BTreeMap::from([("west".to_owned(), "left".to_owned())])
    );
    assert_eq!(published.set.pieces, ["left"]);
    // Apps that have the retired icon can still update it.
    let names: Vec<&String> = published.pieces[0].keys().collect();
    assert_eq!(names, ["left", "old", "right"]);
    let path = |name: &str| serde_json::to_string(&published.pieces[0][name]).expect("JSON");
    assert!(path("left").contains("m2 2h4v12"));
    assert!(path("right").contains("m14 2h-4v12"), "{}", path("right"));
    assert_eq!(
        published.set.summary.conditions,
        Some("Keep the licence's notice.")
    );
    assert_eq!(published.set.summary.author.url, None);
}

#[test]
fn a_large_library_is_in_pieces() {
    let padding = " ".repeat(100 * 1024);
    let icons: Vec<String> = (0..7)
        .map(|index| format!("\"i{index}\": {{\"body\": \"{SQUARE}{padding}\"}}"))
        .collect();
    let published = published(&library(&icons.join(","), "")).expect("it can be published");
    assert_eq!(published.set.pieces, ["i0", "i3", "i6"]);
    assert_eq!(published.pieces.len(), 3);
}

#[test]
fn names_must_make_constants() {
    assert_eq!(constant("arrow-left"), "ARROW_LEFT");
    assert_eq!(constant("3d"), "ICON_3D");
    let error = |name: &str, other: &str| {
        let icons = format!(
            "\"{name}\": {{\"body\": \"{SQUARE}\"}}, \"{other}\": {{\"body\": \"{SQUARE}\"}}"
        );
        published(&library(&icons, "")).expect_err("a bad name")
    };
    for name in ["Arrow", "a--b", "-a", "a_b", "../a"] {
        assert!(
            matches!(error(name, "fine"), PublishError::Name(_)),
            "{name}"
        );
    }
    assert!(matches!(
        error("3d", "icon-3d"),
        PublishError::Constant { .. }
    ));
}

#[test]
fn what_is_left_out_needs_no_drawing() {
    let library = library("\"bad\": {\"body\": \"<path\"}", "");
    assert!(matches!(
        published(&library),
        Err(PublishError::Import { .. })
    ));
    let left_out = BTreeMap::from([("test/bad".to_owned(), "It is damaged.".to_owned())]);
    let published = publish(&chosen(), &library, &left_out, None).expect("nothing is left");
    assert_eq!(published.set.summary.count, 0);
}

#[test]
fn the_list_of_libraries_is_in_order() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sources = Sources::load(&root.join("sets.toml")).expect("the list");
    let mut names: Vec<&str> = sources.sets.iter().map(|set| set.name.as_str()).collect();
    names.sort_unstable();
    let count = names.len();
    names.dedup();
    assert_eq!(names.len(), count, "a library is listed twice");
    for entry in root.join("licences").read_dir().expect("the licences") {
        let path = entry.expect("a file").path();
        let name = path.file_stem().and_then(|name| name.to_str());
        assert!(
            name.is_some_and(|name| names.contains(&name)),
            "{} is for no library",
            path.display()
        );
    }
    let missing = Sources::load(&root.join("none.toml")).expect_err("no file");
    assert!(matches!(missing, SourceError::Read { .. }));
}

#[test]
fn samples_are_familiar_and_small() {
    let large = format!("<path d='M2 2h4v12H2z{}'/>", "M2 2h4v12H2z".repeat(500));
    let mut icons = vec![
        format!("\"user\": {{\"body\": \"{large}\"}}"),
        format!("\"zz-home\": {{\"body\": \"{SQUARE}\"}}"),
    ];
    icons.extend((10..40).map(|index| format!("\"i{index}\": {{\"body\": \"{SQUARE}\"}}")));
    let published = published(&library(&icons.join(","), "")).expect("it can be published");
    let samples = published.samples();
    assert_eq!(samples.len(), 6);
    assert!(samples.contains_key("zz-home") && !samples.contains_key("user"));
}
