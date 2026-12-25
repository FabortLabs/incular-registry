use crate::ui::{
    avatar::{Avatar, AvatarStack},
    button::{Button, ButtonVariant},
    empty::{Empty, EmptyFrame},
    icons::lucide,
    input::Input,
    vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let actions = Wrap::new([
        Button::new("Create a project").on_press(|| {}),
        Button::new("Import one")
            .variant(ButtonVariant::Outline)
            .on_press(|| {}),
    ])
    .spacing(8.0)
    .run_spacing(8.0);
    Empty::new("No projects yet")
        .description("Projects keep the files, people and plans of one thing together.")
        .icon(|color| vector(lucide::FOLDER, 20.0, color))
        .actions(actions)
        .into()
}

/// Outline
///
/// For a list that will have a frame too.
pub fn outline() -> Widget {
    Empty::new("Nothing in the cloud")
        .description("Upload files to open them from anywhere.")
        .icon(|color| vector(lucide::CLOUD_UPLOAD, 20.0, color))
        .frame(EmptyFrame::Outline)
        .actions(Button::new("Upload files").variant(ButtonVariant::Outline))
        .into()
}

/// Background
pub fn background() -> Widget {
    Empty::new("You are all caught up")
        .description("New notifications will show up here.")
        .icon(|color| vector(lucide::BELL, 20.0, color))
        .frame(EmptyFrame::Fill)
        .into()
}

/// With avatars
///
/// Anything can be above the title.
pub fn avatars() -> Widget {
    let team = ["Ada Lovelace", "Alan Turing", "Grace Hopper"].map(Avatar::new);
    Empty::new("No one is here")
        .description("Invite people to work on this together.")
        .media(AvatarStack::new(team))
        .actions(Button::new("Invite people"))
        .into()
}

/// With a search field
pub fn search() -> Widget {
    let query = TextEditingController::new();
    let field = Input::new("Search", query).placeholder("Search for pages");
    Empty::new("There is no such page")
        .description("It may have moved. Try to find it by name.")
        .actions(SizedBox::new().width(260.0).child(field))
        .into()
}
