# Combobox

A select with a search field, for long lists of options.

```sh
cargo incular add combobox
```

- Works with incular 0.1.6
- Also adds: field_popover, input, option_list, popup, theme

## Usage

```rust
use crate::ui::combobox::Combobox;
use incular::prelude::*;

pub fn preview() -> Widget {
    let language = Signal::new(Some("rust"));
    let languages = [
        ("go", "Go"),
        ("kotlin", "Kotlin"),
        ("python", "Python"),
        ("rust", "Rust"),
        ("swift", "Swift"),
    ];
    let field = Combobox::new(
        "Language",
        language,
        languages.map(|(value, label)| (value, label.to_owned())),
    )
    .placeholder("Pick a language");
    SizedBox::new().width(240.0).child(field).into()
}

/// Nothing chosen
///
/// The placeholder says what to do.
pub fn placeholder() -> Widget {
    let planet = Signal::new(None);
    let planets = ["Mercury", "Venus", "Earth", "Mars"];
    let field = Combobox::new(
        "Planet",
        planet,
        planets.map(|planet| (planet, planet.to_owned())),
    )
    .placeholder("Pick a planet");
    SizedBox::new().width(240.0).child(field).into()
}
```

## Examples

### Nothing chosen

The placeholder says what to do.

```rust
use crate::ui::combobox::Combobox;
use incular::prelude::*;

pub fn placeholder() -> Widget {
    let planet = Signal::new(None);
    let planets = ["Mercury", "Venus", "Earth", "Mars"];
    let field = Combobox::new(
        "Planet",
        planet,
        planets.map(|planet| (planet, planet.to_owned())),
    )
    .placeholder("Pick a planet");
    SizedBox::new().width(240.0).child(field).into()
}
```

### Disabled

```rust
use crate::ui::combobox::Combobox;
use incular::prelude::*;

pub fn disabled() -> Widget {
    let field = Combobox::new("Region", Signal::new(Some(1)), [(1, "Europe".to_owned())]);
    SizedBox::new()
        .width(240.0)
        .child(field.enabled(false))
        .into()
}
```

## ui/combobox.rs

```rust
//! A select with a search field, for long lists of options.

use super::{
    field_popover::{FieldPopover, PanelHandle},
    input::Input,
    option_list::{ListOption, OptionList, OptionListState},
    popup::PopupWidth,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// A searchable select bound to a signal you own. `None` shows the
/// placeholder.
#[derive(Clone)]
pub struct Combobox<T> {
    label: String,
    selected: Signal<Option<T>>,
    options: Rc<[(T, String)]>,
    placeholder: String,
    enabled: bool,
    on_change: Option<Rc<dyn Fn(T)>>,
}

impl<T: Clone + PartialEq + 'static> Combobox<T> {
    /// `label` is the accessible name; it is not drawn. Each option is a
    /// value and its text.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        selected: Signal<Option<T>>,
        options: impl IntoIterator<Item = (T, String)>,
    ) -> Self {
        Self {
            label: label.into(),
            selected,
            options: options.into_iter().collect(),
            placeholder: String::new(),
            enabled: true,
            on_change: None,
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Called with the new value after the user picks an option.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(T) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn option(&self, value: &T, label: &str, panel: &PanelHandle) -> ListOption {
        let (picked, panel) = (value.clone(), panel.clone());
        let (selected, on_change) = (self.selected.clone(), self.on_change.clone());
        let mut option = ListOption::new(label, move || {
            selected.set(Some(picked.clone()));
            panel.close();
            if let Some(on_change) = &on_change {
                on_change(picked.clone());
            }
        });
        option.chosen = self.selected.get().as_ref() == Some(value);
        option
    }

    /// The search field and the options under it.
    fn panel(&self, panel: &PanelHandle) -> Widget {
        let (combobox, panel) = (self.clone(), panel.clone());
        Widget::with_mounted_value_and_deactivate(
            || (TextEditingController::new(), OptionListState::default()),
            move |(query, state), context| {
                let options = combobox
                    .options
                    .iter()
                    .map(|(value, label)| combobox.option(value, label, &panel));
                let list = OptionList::new(options, &query.text(), state.clone());
                let (keys, state) = (list.clone(), state.clone());
                let search = Input::new(format!("Search {}", combobox.label), query.clone())
                    .placeholder("Search")
                    // The best match is ready for Enter.
                    .on_change(move |_| state.highlight(Some(0)))
                    .on_key(move |event| keys.on_search_key(event));
                Column::new([
                    Widget::from(Padding::new(EdgeInsets::all(PADDING), search)),
                    Flexible::new(list.view(&combobox.label, &Theme::of(context))).into(),
                ])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .into()
            },
            |_| {},
        )
    }
}

const PADDING: f32 = 4.0;

impl<T: Clone + PartialEq + 'static> From<Combobox<T>> for Widget {
    fn from(value: Combobox<T>) -> Self {
        Builder::new(move |_| {
            let selected = value.selected.get();
            let shown = value
                .options
                .iter()
                .find(|(option, _)| Some(option) == selected.as_ref())
                .map(|(_, label)| label.clone());
            let combobox = value.clone();
            FieldPopover::new(value.label.clone(), shown, move |_, panel| {
                combobox.panel(panel)
            })
            .placeholder(value.placeholder.clone())
            .enabled(value.enabled)
            .width(PopupWidth::Anchor)
            .padding(0.0)
            .into()
        })
        .into()
    }
}
```
