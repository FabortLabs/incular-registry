use crate::ui::{
    icon::{Glyph, icon},
    list::List,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    List::bulleted(["Unlimited projects", "Email support", "Ten members"]).into()
}

/// Numbered
pub fn numbered() -> Widget {
    List::numbered(["Create an account", "Invite your team", "Start a project"]).into()
}

/// Your own marks
pub fn marked() -> Widget {
    List::marked(["Backed up daily", "Encrypted", "Yours"], |_, theme| {
        icon(Glyph::Check, 16.0, theme.foreground)
    })
    .into()
}
