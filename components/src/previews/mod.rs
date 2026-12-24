//! One example per component. The registry shows this source as the usage of
//! the component, the gallery runs it, and the tests render it.

use incular::prelude::Widget;

macro_rules! previews {
    ($($name:ident $($opening:ident $opener:literal)? $([$height:literal])?),+ $(,)?) => {
        $(mod $name;)+

        /// Every preview, by component name.
        pub const PREVIEWS: &[Preview] = &[$(Preview {
            name: stringify!($name),
            opening: opening(&[$(Opening::$opening($opener))?]),
            height: height(&[$($height)?]),
            build: $name::preview,
        }),+];
    };
}

const fn opening(given: &[Opening]) -> Option<Opening> {
    match given {
        [opening] => Some(*opening),
        _ => None,
    }
}

const fn height(given: &[u16]) -> u16 {
    match given {
        [height] => *height,
        _ => 300,
    }
}

/// What shows a component that is closed at first: the accessible name of
/// the control, and what to do to it.
#[derive(Clone, Copy)]
pub enum Opening {
    /// Clicks a button.
    Press(&'static str),
    /// Rests the pointer on a button.
    Hover(&'static str),
    /// Clicks a text field and types a letter `a`.
    Type(&'static str),
    /// Right-clicks a group.
    RightClick(&'static str),
}

/// An example of one component.
#[derive(Clone, Copy)]
pub struct Preview {
    /// The component's name in the registry.
    pub name: &'static str,
    pub opening: Option<Opening>,
    /// The height of its image, in logical pixels.
    pub height: u16,
    /// Creates the example with its own state. Call it once, outside the
    /// app's build closure.
    pub build: fn() -> Widget,
}

previews![
    alert,
    alert_dialog Press "Delete account",
    badge,
    button,
    card,
    carousel,
    checkbox,
    context_menu RightClick "Photo",
    dialog Press "Delete project",
    drawer Press "Notifications",
    file_tree,
    hover_card Hover "@ada",
    image_zoom Press "Enlarge green hills",
    input,
    kbd,
    menu Press "File",
    menubar,
    navigation_menu Press "Products",
    popover Press "Resize",
    progress,
    radio_group,
    resizable,
    scroll_area,
    select Press "Fruit",
    separator,
    sheet Press "Edit profile",
    sonner Press "Send invitation",
    switch,
    tabs,
    tooltip Hover "Save",
];
