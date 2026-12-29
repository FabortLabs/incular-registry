//! The examples of the components, one function for each.
//!
//! Its documentation is its title and maybe a description. The registry shows
//! the source, the gallery and the site run it, and the tests render it.

use incular::prelude::Widget;

/// Lists the components of a group. `preview` in the component's file is its
/// main example, and the functions in braces are the others:
///
/// ```text
/// menu Press "File" [340] { shortcuts, aligned [200 below] },
/// ```
///
/// The main example can need something done to it to show what it is, and is
/// 300 pixels high unless brackets say otherwise. The others are as high as
/// what they draw. One that fills its window needs a height, and `below` when
/// something opens under it.
///
/// The examples of a `wide` group are whole windows: they are 960 pixels wide
/// and not 480, without space around them.
macro_rules! previews {
    ($group:literal $($wide:ident)?; $(
        $name:ident $($opening:ident $opener:literal)? $([$height:literal])?
        $({ $($example:ident $([$room:literal $($below:ident)?])?),+ $(,)? })?
    ),+ $(,)?) => {
        $(mod $name;)+

        const WIDE: bool = !concat!($(stringify!($wide))?).is_empty();

        /// The previews of this group, by component name.
        pub const PREVIEWS: &[$crate::previews::Preview] = &[$($crate::previews::Preview {
            name: concat!($group, stringify!($name)),
            examples: &[
                $crate::previews::main_example(
                    &[$($crate::previews::Opening::$opening($opener))?],
                    &[$($height)?],
                    WIDE,
                    $name::preview,
                ),
                $($($crate::previews::Example {
                    name: stringify!($example),
                    opening: None,
                    height: $crate::previews::first(&[$($room)?]),
                    below: !concat!($($(stringify!($below))?)?).is_empty(),
                    wide: WIDE,
                    build: $name::$example,
                },)+)?
            ],
        }),+];
    };
}

const fn main_example(
    opening: &[Opening],
    height: &[u16],
    wide: bool,
    build: fn() -> Widget,
) -> Example {
    let opening = match opening {
        [opening] => Some(*opening),
        _ => None,
    };
    Example {
        name: "preview",
        opening,
        height: match first(height) {
            None => Some(300),
            given => given,
        },
        below: opening.is_some(),
        wide,
        build,
    }
}

const fn first(given: &[u16]) -> Option<u16> {
    match given {
        [height] => Some(*height),
        _ => None,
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

/// The examples of one component.
#[derive(Clone, Copy)]
pub struct Preview {
    /// The component's name in the registry.
    pub name: &'static str,
    /// The main one first. There is always one.
    pub examples: &'static [Example],
}

#[derive(Clone, Copy)]
pub struct Example {
    /// The name of its function.
    pub name: &'static str,
    pub opening: Option<Opening>,
    /// The height of its image, in logical pixels, or as high as its content.
    pub height: Option<u16>,
    /// Whether something opens under it, so that it belongs at the top.
    pub below: bool,
    /// Whether it is a whole window, 960 pixels wide.
    pub wide: bool,
    /// Creates the example with its own state. Call it once, outside the
    /// app's build closure.
    pub build: fn() -> Widget,
}

mod assistantui;
mod astryx;
mod bklit;
mod bklit_blocks;
mod blocks;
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
        assistantui::PREVIEWS,
        astryx::PREVIEWS,
        blocks::PREVIEWS,
        bklit::PREVIEWS,
        bklit_blocks::PREVIEWS,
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
    accordion { multiple, disabled },
    alert { destructive, title_only },
    alert_dialog Press "Delete account" { basic [320], answers [320] },
    aspect_ratio { square, portrait },
    attachment { small, extra_small, tiles [224] },
    autocomplete Type "City" { disabled },
    avatar { sizes, stack, limited_stack },
    badge { secondary, destructive, outline },
    breadcrumb { long },
    bubble { secondary, tinted, outline, ghost, destructive, with_reactions, suggestions },
    button { secondary, outline, ghost, destructive, link, sizes, icon_only, with_icon, loading, disabled },
    button_group { split, icons },
    calendar [340] { range, limits, week_start },
    card { heading, content, form },
    carousel { high },
    chart { stacked_areas [300], stacked_bars [300], values [300], steps [300], goal [300] },
    checkbox { several, indeterminate, label_hidden, disabled },
    code_block { plain, title, line_numbers },
    collapsible { closed, disabled },
    color_picker Press "Accent colour" [380] { plain [380 below], disabled },
    combobox Press "Language" [340] { placeholder [280 below], disabled },
    command [340] { plain [280] },
    context_menu RightClick "Photo",
    data_table [420] { plain, sorting, cells },
    date_picker Press "Due date" [420] { placeholder [420 below], disabled },
    dialog Press "Delete project" { content [360], required [320] },
    drawer Press "Notifications",
    empty [340] { outline, background, avatars, search },
    field { error, group },
    file_tree,
    flow_chart [400],
    form { controls },
    hover_card Hover "@ada",
    image_zoom Press "Enlarge green hills",
    input { field, password, with_icon, invalid, disabled, with_button },
    input_group { trailing, with_icon, button },
    input_mask { date, phone },
    input_otp { four, invalid, disabled },
    item { plain, pressable, list },
    kanban [340],
    kbd { single, in_button },
    label { required, disabled },
    list { numbered, marked },
    marker { separator, border, busy, pressable },
    menu Press "File" { basic [220 below], shortcuts [200 below], aligned [200 below] },
    menubar,
    message { several, attachment, actions },
    message_scroller [380] { handle },
    navigation_menu Press "Products",
    pagination { few },
    phone_input { countries [260 below], invalid, disabled },
    popover Press "Resize" { aligned [220 below] },
    pricing [1140],
    progress { controlled },
    questionnaire [430] { several, text },
    radio_group { empty, disabled },
    rating { read_only, disabled },
    replay,
    resizable { vertical, minimum },
    scroll_area { horizontal },
    select Press "Fruit" { placeholder [220 below], many [340 below], disabled },
    separator { vertical },
    shopping_cart [560] { empty [320] },
    sheet Press "Edit profile" { sides [320] },
    sidebar [452] { icons, floating, inset, end, loading, narrow },
    skeleton { lines, card },
    slider { range, scale, disabled },
    sonner Press "Send invitation" { plain [260], error [260], lasting [260] },
    sortable,
    spinner { sizes, color },
    stepper { titles, controlled },
    switch { with_label, disabled },
    table { text, widths },
    tabs { disabled },
    tags { removable },
    terminal,
    textarea { limit, lines, disabled },
    theme_switcher,
    toggle { with_icon, disabled },
    toggle_group { multiple, icons, disabled },
    tooltip Hover "Save" { on_icon [180], delay [180] },
    trace { failed, nested },
    typography [360] { headings, lead, paragraph, quote, muted },
    vector [200] { sizes, colorful },
    video_player,
];
