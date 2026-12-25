# Preferences panel

Settings to look over and save together.

```sh
cargo incular add toolui/preferences_panel
```

- Works with incular 0.1.6
- Also adds: button, select, separator, switch, theme, toolui/panel

## Usage

```rust
use crate::ui::toolui::preferences_panel::{Preference, PreferencesPanel};
use incular::prelude::*;

pub fn preview() -> Widget {
    PreferencesPanel::new(
        "Notifications",
        [
            Preference::switch("Mentions", "When someone writes your name.", true),
            Preference::switch("Weekly report", "On Mondays, by e-mail.", false),
            Preference::choice(
                "Quiet hours",
                "Nothing makes a sound then.",
                ["Never", "At night", "On weekends"],
                1,
            ),
        ],
        |_| {},
    )
    .into()
}
```

## ui/toolui/preferences_panel.rs

```rust
//! Settings to look over and save together.

use super::{
    super::{
        button::{Button, ButtonVariant},
        select::{Select, SelectOption},
        separator::Separator,
        switch::Switch,
        theme::Theme,
    },
    panel::{actions, heading, panel, receipt, stack},
};
use incular::prelude::*;
use std::rc::Rc;

/// What a preference is set to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Setting {
    On(bool),
    /// One of the options, counted from 0.
    Choice(usize),
}

#[derive(Clone, Debug)]
pub struct Preference {
    name: String,
    about: String,
    setting: Setting,
    options: Vec<String>,
}

impl Preference {
    #[must_use]
    pub fn switch(name: impl Into<String>, about: impl Into<String>, on: bool) -> Self {
        Self {
            name: name.into(),
            about: about.into(),
            setting: Setting::On(on),
            options: Vec::new(),
        }
    }

    #[must_use]
    pub fn choice(
        name: impl Into<String>,
        about: impl Into<String>,
        options: impl IntoIterator<Item = impl Into<String>>,
        chosen: usize,
    ) -> Self {
        Self {
            name: name.into(),
            about: about.into(),
            setting: Setting::Choice(chosen),
            options: options.into_iter().map(Into::into).collect(),
        }
    }
}

/// `on_save` is given the settings in the order of the preferences. Then the
/// panel shrinks to a receipt.
#[derive(Clone)]
pub struct PreferencesPanel {
    title: String,
    preferences: Rc<[Preference]>,
    on_save: Rc<dyn Fn(Vec<Setting>)>,
}

/// What a preference is set to for now.
#[derive(Clone)]
enum Draft {
    On(Signal<bool>),
    Choice(Signal<Option<usize>>),
}

impl Draft {
    fn new(setting: &Setting) -> Self {
        match setting {
            Setting::On(on) => Self::On(Signal::new(*on)),
            Setting::Choice(chosen) => Self::Choice(Signal::new(Some(*chosen))),
        }
    }

    fn set(&self, setting: &Setting) {
        match (self, setting) {
            (Self::On(draft), Setting::On(on)) => {
                draft.set(*on);
            }
            (Self::Choice(draft), Setting::Choice(chosen)) => {
                draft.set(Some(*chosen));
            }
            // A draft is made for its setting, so they are of one kind.
            _ => {}
        }
    }

    fn get(&self) -> Setting {
        match self {
            Self::On(on) => Setting::On(on.get()),
            Self::Choice(chosen) => Setting::Choice(chosen.get().unwrap_or_default()),
        }
    }
}

impl PreferencesPanel {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        preferences: impl IntoIterator<Item = Preference>,
        on_save: impl Fn(Vec<Setting>) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            preferences: preferences.into_iter().collect(),
            on_save: Rc::new(on_save),
        }
    }

    fn row(preference: &Preference, draft: &Draft, theme: &Theme) -> Widget {
        let texts = stack(
            [
                Text::new(preference.name.clone())
                    .style(Theme::label(theme.card_foreground))
                    .into(),
                Text::new(preference.about.clone())
                    .style(Theme::small(theme.muted_foreground))
                    .into(),
            ],
            2.0,
        );
        let control = match draft {
            Draft::On(on) => Switch::new(preference.name.clone(), on.clone()).into(),
            Draft::Choice(chosen) => {
                let options = preference.options.iter().enumerate();
                let options =
                    options.map(|(index, option)| SelectOption::new(index, option.clone()));
                let select = Select::new(preference.name.clone(), chosen.clone(), options);
                SizedBox::new().width(140.0).child(select).into()
            }
        };
        Row::new([Widget::from(Expanded::new(texts)), control])
            .spacing(16.0)
            .into()
    }

    fn build(&self, drafts: &Rc<[Draft]>, saved: &Signal<bool>, theme: &Theme) -> Widget {
        if saved.get() {
            return receipt(theme, true, &self.title, "Saved");
        }
        let changed = self.preferences.iter().zip(drafts.iter());
        // Every draft is read, so that the buttons follow each of them.
        let changed = changed
            .filter(|(preference, draft)| draft.get() != preference.setting)
            .count();
        let mut parts = vec![heading(theme, &self.title, None)];
        for (preference, draft) in self.preferences.iter().zip(drafts.iter()) {
            parts.push(Separator::horizontal().into());
            parts.push(Self::row(preference, draft, theme));
        }
        let (own, back) = (self.clone(), drafts.clone());
        let reset = Button::new("Reset")
            .variant(ButtonVariant::Outline)
            .enabled(changed > 0)
            .on_press(move || {
                for (preference, draft) in own.preferences.iter().zip(back.iter()) {
                    draft.set(&preference.setting);
                }
            });
        let (on_save, drafts, saved) = (self.on_save.clone(), drafts.clone(), saved.clone());
        let save = Button::new("Save").enabled(changed > 0).on_press(move || {
            on_save(drafts.iter().map(Draft::get).collect());
            saved.set(true);
        });
        parts.push(actions([reset.into(), save.into()]));
        panel(theme, &self.title, stack(parts, 14.0))
    }
}

impl From<PreferencesPanel> for Widget {
    fn from(value: PreferencesPanel) -> Self {
        let preferences = value.preferences.clone();
        Self::with_mounted_value(
            move || {
                let drafts = preferences.iter();
                let drafts = drafts.map(|preference| Draft::new(&preference.setting));
                (drafts.collect::<Rc<[Draft]>>(), Signal::new(false))
            },
            move |(drafts, saved), context| value.build(drafts, saved, &Theme::of(context)),
        )
    }
}

// Adapted from Tool UI, <https://github.com/assistant-ui/tool-ui>, under the MIT License:
//
// Copyright (c) 2025 AgentbaseAI Inc.
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
```
