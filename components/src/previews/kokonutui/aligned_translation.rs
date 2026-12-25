use crate::ui::kokonutui::aligned_translation::{AlignedTranslation, Translation};
use incular::prelude::*;

pub fn preview() -> Widget {
    let source = ["Could we", "move", "dinner", "to eight", "tomorrow?"];
    let translations = [
        Translation::new(
            "German",
            [
                ("Könnten wir", 0),
                ("das Abendessen", 2),
                ("morgen", 4),
                ("auf acht", 3),
                ("verschieben?", 1),
            ],
        ),
        Translation::new(
            "French",
            [
                ("Pourrait-on", 0),
                ("décaler", 1),
                ("le dîner", 2),
                ("de demain", 4),
                ("à vingt heures ?", 3),
            ],
        ),
    ];
    SizedBox::new()
        .width(380.0)
        .child(AlignedTranslation::new(source, translations))
        .into()
}
