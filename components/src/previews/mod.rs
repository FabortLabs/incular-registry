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
    /// Rests the pointer on a button or link.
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

mod astryx;
mod bklit;
mod cult;
mod diceui;
mod eightbit;
mod eldoraui;
mod elevenlabs;
mod evilcharts;
mod fancy;
mod fluid;
mod kibo;
mod kokonutui;
mod magicui;
mod motionprimitives;
mod ncdai;
mod neobrutalism;
mod promptkit;
mod react95;
mod reui;
mod smoothui;
mod toolui;
mod uilayouts;
mod wigggle;

/// Every preview: the plain components, then those of each group.
pub fn previews() -> impl Iterator<Item = &'static Preview> {
    [
        PREVIEWS,
        astryx::PREVIEWS,
        bklit::PREVIEWS,
        cult::PREVIEWS,
        diceui::PREVIEWS,
        eightbit::PREVIEWS,
        eldoraui::PREVIEWS,
        elevenlabs::PREVIEWS,
        evilcharts::PREVIEWS,
        fancy::PREVIEWS,
        fluid::PREVIEWS,
        kibo::PREVIEWS,
        kokonutui::PREVIEWS,
        magicui::PREVIEWS,
        motionprimitives::PREVIEWS,
        ncdai::PREVIEWS,
        neobrutalism::PREVIEWS,
        promptkit::PREVIEWS,
        react95::PREVIEWS,
        reui::PREVIEWS,
        smoothui::PREVIEWS,
        toolui::PREVIEWS,
        uilayouts::PREVIEWS,
        wigggle::PREVIEWS,
    ]
    .into_iter()
    .flatten()
}

previews!["";
    accordion,
    alert,
    alert_dialog Press "Delete account",
    aspect_ratio,
    autocomplete Type "City",
    avatar,
    badge,
    breadcrumb,
    button,
    button_group,
    calendar [340],
    card,
    carousel,
    checkbox,
    code_block,
    collapsible,
    color_picker Press "Accent colour" [380],
    combobox Press "Language" [340],
    command [340],
    context_menu RightClick "Photo",
    data_table [420],
    date_picker Press "Due date" [420],
    dialog Press "Delete project",
    drawer Press "Notifications",
    field,
    file_tree,
    form,
    hover_card Hover "@ada",
    image_zoom Press "Enlarge green hills",
    input,
    input_group,
    input_mask,
    input_otp,
    item,
    kanban [340],
    kbd,
    label,
    list,
    menu Press "File",
    menubar,
    navigation_menu Press "Products",
    pagination,
    phone_input,
    popover Press "Resize",
    progress,
    radio_group,
    rating,
    resizable,
    scroll_area,
    select Press "Fruit",
    separator,
    sheet Press "Edit profile",
    skeleton,
    slider,
    sonner Press "Send invitation",
    sortable,
    spinner,
    stepper,
    switch,
    table,
    tabs,
    tags,
    terminal,
    textarea,
    theme_switcher,
    toggle,
    toggle_group,
    tooltip Hover "Save",
    typography [360],
    vector [200],
    video_player,
];
