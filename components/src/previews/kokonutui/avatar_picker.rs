use crate::ui::kokonutui::{
    avatar_picker::AvatarPicker,
    face::{Face, face},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let seeds = ["Ada", "Linus", "Grace", "Edsger", "Barbara"];
    AvatarPicker::new(Signal::new("Grace".into()), seeds).into()
}

/// The face alone
pub fn alone() -> Widget {
    let names = ["Maya Chen", "Tomás Rivera", "Ines Haddad", "Jun Park"];
    let faces = names.map(|name| ClipRRect::new(16.0, face(Face::new(name), 72.0)));
    Row::new(faces)
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0)
        .into()
}
