use crate::ui::eightbit::{character_sheet::CharacterSheet, hud_bar::HudKind, pixel::sprite};
use incular::prelude::*;

const KNIGHT: [&str; 12] = [
    "....33......",
    "...3333.....",
    "...0000.....",
    "..000000....",
    "..011110....",
    "..000000..0.",
    "...0000...0.",
    ".2222222..0.",
    "222222220.0.",
    "2.2222.20444",
    "..2222....4.",
    "..5..5......",
];

pub fn preview() -> Widget {
    let colors = [
        Color::rgba(148, 163, 184, 255),
        Color::rgba(24, 24, 27, 255),
        Color::rgba(37, 99, 235, 255),
        Color::rgba(220, 38, 38, 255),
        Color::rgba(180, 83, 9, 255),
        Color::rgba(63, 63, 70, 255),
    ];
    let knight = Center::new(sprite(&KNIGHT, &colors, Size::new(60.0, 60.0)));
    CharacterSheet::new("Sir Brannoc", "knight", 14, knight)
        .bar(HudKind::Health, 82.0, 120.0)
        .bar(HudKind::Mana, 24.0, 40.0)
        .bar(HudKind::Experience, 610.0, 900.0)
        .ability("Strength", 17)
        .ability("Wit", 9)
        .ability("Speed", 11)
        .ability("Luck", 13)
        .into()
}
