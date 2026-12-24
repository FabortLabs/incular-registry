use crate::ui::{
    icon::{Glyph, icon},
    list::List,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        List::bulleted(["Unlimited projects", "Email support"]),
        List::numbered(["Create an account", "Invite your team"]),
        List::marked(["Backed up daily", "Encrypted"], |_, theme| {
            icon(Glyph::Check, 16.0, theme.foreground)
        }),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(20.0)
    .into()
}
