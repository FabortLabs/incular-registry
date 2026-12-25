use crate::ui::eightbit::{
    inventory::{Inventory, Item, Rarity},
    pixel::sprite,
};
use incular::prelude::*;

const SWORD: [&str; 8] = [
    "......00", ".....000", "....000.", "1..000..", ".1000...", "..10....", ".2.1....", "2...1...",
];
const FLASK: [&str; 8] = [
    "..1111..", "...00...", "...00...", "..0000..", ".022220.", "02222220", "02222220", ".000000.",
];
const COIN: [&str; 8] = [
    "..0000..", ".011110.", "01122110", "01121110", "01122110", "01111110", ".011110.", "..0000..",
];
const KEY: [&str; 8] = [
    ".000....", "0...0...", "0...0...", ".000....", "..0.....", "..00....", "..0.....", "..00....",
];

pub fn preview() -> Widget {
    let art = |rows: &'static [&'static str], colors: [Color; 3]| {
        sprite(rows, &colors, Size::new(32.0, 32.0))
    };
    let (steel, gold) = (
        Color::rgba(148, 163, 184, 255),
        Color::rgba(234, 179, 8, 255),
    );
    let (brown, red) = (Color::rgba(180, 83, 9, 255), Color::rgba(220, 38, 38, 255));
    let dark = Color::rgba(161, 98, 7, 255);
    Inventory::new(
        "Bag",
        5,
        15,
        [
            Item::new(
                "Moon blade",
                "Cuts what is not there.",
                art(&SWORD, [steel, gold, brown]),
            )
            .rarity(Rarity::Legendary),
            Item::new(
                "Red flask",
                "Gives back 40 health.",
                art(&FLASK, [steel, brown, red]),
            )
            .count(3)
            .rarity(Rarity::Rare),
            Item::new(
                "Coin",
                "Merchants like them.",
                art(&COIN, [dark, gold, dark]),
            )
            .count(96),
            Item::new(
                "Cellar key",
                "It smells of salt.",
                art(&KEY, [gold, gold, gold]),
            )
            .rarity(Rarity::Epic),
        ],
        Signal::new(Some(0)),
    )
    .into()
}
