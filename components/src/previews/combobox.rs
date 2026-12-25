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
