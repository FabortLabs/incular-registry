//! What is read from Rust sources for the pages.

use incular_registry::{
    api::{Offer, Part, offers},
    highlight,
    theme::Themes,
};

/// The marked parts of the source, as `class:text`.
fn marks(source: &str) -> Vec<String> {
    let html = highlight::rust(source).0;
    html.split("<span class=\"")
        .skip(1)
        .filter_map(|part| part.split_once("</span>")?.0.split_once("\">"))
        .map(|(class, text)| format!("{class}:{text}"))
        .collect()
}

fn text(source: &str) -> String {
    let mut text = String::new();
    let mut tag = false;
    for c in highlight::rust(source).0.chars() {
        match c {
            '<' => tag = true,
            '>' if tag => tag = false,
            _ if tag => {}
            _ => text.push(c),
        }
    }
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
}

#[test]
fn tokens_are_told_apart() {
    assert_eq!(
        marks("pub fn go(x: Size) { x.max(1.5); vec![2] } // done"),
        [
            "k:pub",
            "k:fn",
            "f:go",
            "t:Size",
            "f:max",
            "n:1.5",
            "a:vec",
            "n:2",
            "c:// done"
        ]
    );
    assert_eq!(marks("0..10"), ["n:0", "n:10"]);
    assert_eq!(marks("1.max(2)"), ["n:1", "f:max", "n:2"]);
    assert_eq!(marks("&'a str"), Vec::<String>::new());
    assert_eq!(marks(r"['a', '\'', '\\', '…']").len(), 4);
    assert_eq!(marks("#[must_use]\nx"), ["a:#[must_use]"]);
    assert_eq!(marks("/* a\nb */ x"), ["c:/* a\nb */"]);
}

#[test]
fn strings_end_where_they_do() {
    assert_eq!(marks(r#""a // b" x"#).len(), 1);
    assert_eq!(marks(r#""a \" b" x"#).len(), 1);
    assert_eq!(marks(r##"r#"a " b"# x"##).len(), 1);
}

#[test]
fn text_is_kept_even_when_it_is_cut_off() {
    for source in [
        "\"open",
        "'",
        "'\\",
        "/*",
        "#[",
        "r#\"",
        "1.",
        "é'é'\"é",
        "<T> && \"&lt;\"",
    ] {
        assert_eq!(text(source), source);
    }
}

#[test]
fn themes_need_both_functions_with_the_same_colors() {
    let source = "impl Theme {\n    pub fn light() -> Self {\n        Self {\n            primary: \
                  hex(0x18_18_1b),\n            radius: 8.0,\n        }\n    }\n\n    pub fn \
                  dark() -> Self {\n        Self {\n            primary: hex(0xfafafa),\n        \
                  }\n    }\n}\n";
    let themes = Themes::read(source).expect("two themes");
    assert_eq!(themes.tokens, ["primary"]);
    assert_eq!(themes.light, ["18181b"]);
    assert_eq!(themes.dark, ["fafafa"]);
    assert_eq!(Themes::read(&source.replace("dark", "dim")), None);
    assert_eq!(Themes::read(&source.replacen("primary", "other", 1)), None);
}

#[test]
fn a_reference_has_what_is_public() {
    let source = "/// How big.\n///\n/// More.\n#[derive(Default)]\npub enum Size {\n    Small,\n    \
                  /// Usual.\n    #[default]\n    Fixed(f32, u8),\n}\n\npub struct Card {\n    pub title: \
                  Option<String>,\n    hidden: u8,\n}\n\nimpl Card {\n    /// Sets it.\n    pub fn \
                  size(mut self, size: Size) -> Self { self }\n    fn inner(&self) {}\n}\n\nimpl \
                  Clone for Card { fn clone(&self) -> Self { Self } }\n\npub fn cards(count: usize) \
                  -> Vec<Card> { vec![] }\nstruct Private;\n";
    let part = |code: &str, description: &str| Part {
        code: code.to_owned(),
        description: description.to_owned(),
    };
    let offer = |name: &str, description: &str, parts| Offer {
        name: name.to_owned(),
        description: description.to_owned(),
        parts,
    };
    assert_eq!(
        offers(source).expect("Rust"),
        [
            offer(
                "Size",
                "How big.",
                vec![
                    part("Small", ""),
                    part("Fixed(f32, u8)", "The default. Usual.")
                ]
            ),
            offer(
                "Card",
                "",
                vec![
                    part("title: Option<String>", ""),
                    part("fn size(self, size: Size) -> Self", "Sets it."),
                ]
            ),
            offer(
                "cards",
                "",
                vec![part("fn cards(count: usize) -> Vec<Card>", "")]
            ),
        ]
    );
}
