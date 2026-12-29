use crate::ui::{cult::collab_avatar::CollabAvatar, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    let people = [
        ("Ada Lovelace", 0x7c_3a_ed),
        ("Grace Hopper", 0x05_96_69),
        ("Alan Kay", 0xdb_27_77),
        ("Barbara Liskov", 0xd9_77_06),
        ("Ken", 0x25_63_eb),
    ];
    let row = |size: f32| {
        let people = people.map(|(name, color)| CollabAvatar::new(name, hex(color)).size(size));
        Row::new(people)
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0)
    };
    Column::new([row(28.0), row(40.0), row(56.0)])
        .main_axis_size(MainAxisSize::Min)
        .spacing(20.0)
        .into()
}
