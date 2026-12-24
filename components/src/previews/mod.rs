//! One example per component. The registry shows this source as the usage of
//! the component, the gallery runs it, and the tests render it.

use incular::prelude::Widget;

macro_rules! previews {
    ($group:literal; $($name:ident $($opening:ident $opener:literal)? $([$height:literal])?),+ $(,)?) => {
        $(mod $name;)+

        /// The previews of this group, by component name.
        pub const PREVIEWS: &[$crate::previews::Preview] = &[$($crate::previews::Preview {
            name: concat!($group, stringify!($name)),
            opening: $crate::previews::opening(&[$($crate::previews::Opening::$opening($opener))?]),
            height: $crate::previews::height(&[$($height)?]),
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

mod diceui;
mod eightbit;
mod elevenlabs;
mod evilcharts;
mod kibo;
mod magicui;
mod neobrutalism;

/// Every preview: the plain components, then those of each group.
pub fn previews() -> impl Iterator<Item = &'static Preview> {
    [
        PREVIEWS,
        diceui::PREVIEWS,
        eightbit::PREVIEWS,
        elevenlabs::PREVIEWS,
        evilcharts::PREVIEWS,
        kibo::PREVIEWS,
        magicui::PREVIEWS,
        neobrutalism::PREVIEWS,
    ]
    .into_iter()
    .flatten()
}

previews!["";
    alert,
    alert_dialog Press "Delete account",
previews![
    accordion,
    alert,
    aspect_ratio,
    avatar,
    badge,
    breadcrumb,
    button,
    button_group,
    card,
    carousel,
    checkbox,
    context_menu RightClick "Photo",
    code_block,
    collapsible,
    dialog Press "Delete project",
    drawer Press "Notifications",
    file_tree,
    hover_card Hover "@ada",
    image_zoom Press "Enlarge green hills",
    input,
    item,
    kbd,
    label,
    list,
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
    pagination,
    popover Press "Resize",
    progress,
    radio_group,
    rating,
    select Press "Fruit",
    separator,
    skeleton,
    spinner,
    stepper,
    switch,
    table,
    tabs,
    terminal,
    theme_switcher,
    toggle,
    toggle_group,
    tooltip Hover "Save",
    typography [360],
];
