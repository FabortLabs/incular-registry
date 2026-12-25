use crate::ui::combobox::Combobox;
use incular::prelude::*;

pub fn preview() -> Widget {
    let language = Signal::new(Some("rust"));
    let languages = [
        ("go", "Go"),
        ("kotlin", "Kotlin"),
        ("python", "Python"),
        ("rust", "Rust"),
        ("swift", "Swift"),
    ];
    let field = Combobox::new(
        "Language",
        language,
        languages.map(|(value, label)| (value, label.to_owned())),
    )
    .placeholder("Pick a language");
    SizedBox::new().width(240.0).child(field).into()
}

/// Nothing chosen
///
/// The placeholder says what to do.
pub fn placeholder() -> Widget {
    let planet = Signal::new(None);
    let planets = ["Mercury", "Venus", "Earth", "Mars"];
    let field = Combobox::new(
        "Planet",
        planet,
        planets.map(|planet| (planet, planet.to_owned())),
    )
    .placeholder("Pick a planet");
    SizedBox::new().width(240.0).child(field).into()
}

/// Disabled
pub fn disabled() -> Widget {
    let field = Combobox::new("Region", Signal::new(Some(1)), [(1, "Europe".to_owned())]);
    SizedBox::new()
        .width(240.0)
        .child(field.enabled(false))
        .into()
}
