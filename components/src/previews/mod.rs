//! One example per component. The registry shows this source as the usage of
//! the component, the gallery runs it, and the tests render it.

use incular::prelude::Widget;

macro_rules! previews {
    ($($name:ident $(opens with $opener:literal)?),+ $(,)?) => {
        $(mod $name;)+

        /// Every preview, by component name.
        pub const PREVIEWS: &[Preview] = &[$(Preview {
            name: stringify!($name),
            opener: opener(&[$($opener)?]),
            build: $name::preview,
        }),+];
    };
}

const fn opener(label: &[&'static str]) -> Option<&'static str> {
    match label {
        [label] => Some(label),
        _ => None,
    }
}

/// An example of one component.
#[derive(Clone, Copy)]
pub struct Preview {
    /// The component's name in the registry.
    pub name: &'static str,
    /// The accessible name of the control that opens the component, for one
    /// that is closed at first.
    pub opener: Option<&'static str>,
    /// Creates the example with its own state. Call it once, outside the
    /// app's build closure.
    pub build: fn() -> Widget,
}

previews![
    alert,
    badge,
    button,
    card,
    checkbox,
    dialog opens with "Delete project",
    input,
    kbd,
    menu opens with "File",
    popover opens with "Resize",
    progress,
    radio_group,
    select opens with "Fruit",
    separator,
    switch,
    tabs,
    tooltip,
];
