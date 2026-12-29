//! Asks what an app may do with data, before it does any of it.

use super::super::{
    button::{Button, ButtonVariant},
    dialog::Dialog,
    switch::Switch,
    theme::Theme,
};
use incular::prelude::*;
use std::{collections::BTreeSet, rc::Rc};

/// Something the data is for.
#[derive(Clone, Debug)]
pub struct Purpose {
    name: String,
    about: String,
    needed: bool,
}

impl Purpose {
    #[must_use]
    pub fn new(name: impl Into<String>, about: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            about: about.into(),
            needed: false,
        }
    }

    /// The app does not work without it, so it cannot be refused.
    #[must_use]
    pub const fn needed(mut self) -> Self {
        self.needed = true;
        self
    }
}

/// Nothing is allowed until there is an answer. The answer is a signal you
/// own and keep: `None` shows the banner, else it holds the names that are
/// allowed. Set it to `None` to ask again.
#[derive(Clone)]
pub struct ConsentBanner {
    title: String,
    about: String,
    purposes: Rc<[Purpose]>,
    allowed: Signal<Option<BTreeSet<String>>>,
}

#[derive(Clone)]
struct Local {
    choosing: Signal<bool>,
    /// A switch for each purpose.
    switches: Rc<[Signal<bool>]>,
}

impl ConsentBanner {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        about: impl Into<String>,
        purposes: impl IntoIterator<Item = Purpose>,
        allowed: Signal<Option<BTreeSet<String>>>,
    ) -> Self {
        Self {
            title: title.into(),
            about: about.into(),
            purposes: purposes.into_iter().collect(),
            allowed,
        }
    }

    /// Answers with the purposes that `is_on` is true for.
    fn answer(&self, is_on: impl Fn(usize) -> bool) {
        let purposes = self.purposes.iter().enumerate();
        let allowed = purposes.filter(|(index, purpose)| purpose.needed || is_on(*index));
        let allowed = allowed.map(|(_, purpose)| purpose.name.clone());
        self.allowed.set(Some(allowed.collect()));
    }

    fn choices(&self, local: &Local, theme: &Theme) -> Widget {
        let rows = self.purposes.iter().zip(local.switches.iter());
        let rows = rows.map(|(purpose, on)| {
            let name = Text::new(purpose.name.clone()).style(Theme::label(theme.foreground));
            let about = Text::new(purpose.about.clone());
            let about = about.style(Theme::text(theme.muted_foreground));
            let words = Column::new([name, about])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(4.0);
            let switch = Switch::new(purpose.name.clone(), on.clone()).enabled(!purpose.needed);
            let row = Row::new([Widget::from(Expanded::new(words)), switch.into()]);
            Container::new()
                .padding(EdgeInsets::all(14.0))
                .decoration(
                    BoxDecoration::new()
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(row.spacing(16.0))
        });
        Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(10.0)
            .into()
    }

    fn banner(&self, local: &Local, theme: &Theme) -> Widget {
        let title = Text::new(self.title.clone()).style(Theme::label(theme.popover_foreground));
        let about = Text::new(self.about.clone()).style(Theme::text(theme.muted_foreground));
        let words = Column::new([title, about])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(6.0);
        // Refusing is as easy as accepting.
        let (reject, accept) = (self.clone(), self.clone());
        let choosing = local.choosing.clone();
        let reject = Button::new("Reject all").on_press(move || reject.answer(|_| false));
        let accept = Button::new("Accept all").on_press(move || accept.answer(|_| true));
        let customize = Button::new("Customize").on_press(move || {
            choosing.set(true);
        });
        let buttons = Wrap::new([
            reject.variant(ButtonVariant::Secondary),
            accept.variant(ButtonVariant::Secondary),
            customize,
        ])
        .spacing(8.0)
        .run_spacing(8.0);
        let line = Container::new().height(1.0).color(theme.border);
        let all = Column::new([
            Widget::from(Padding::new(EdgeInsets::all(18.0), words)),
            line.into(),
            Padding::new(EdgeInsets::all(14.0), buttons).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let banner = Container::new()
            .decoration(theme.popover_decoration())
            .child(all);
        Semantics::new(banner)
            .role(SemanticRole::Region)
            .label(self.title.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let shown = if self.allowed.get().is_none() {
            self.banner(local, theme)
        } else {
            SizedBox::shrink().into()
        };
        let (inside, own) = (self.clone(), local.clone());
        let (save, switches) = (self.clone(), local.clone());
        let dialog = Dialog::new("What may we use?", local.choosing.clone())
            .description("Change your mind at any time in the settings.")
            .content(move |context| inside.choices(&own, &Theme::of(context)))
            .actions(move || {
                let (save, switches) = (save.clone(), switches.clone());
                let save = Button::new("Save my choice").on_press(move || {
                    switches.choosing.set(false);
                    save.answer(|index| switches.switches[index].get_untracked());
                });
                vec![save.into()]
            });
        Column::new([shown, dialog.into()])
            .main_axis_size(MainAxisSize::Min)
            .into()
    }
}

impl From<ConsentBanner> for Widget {
    fn from(value: ConsentBanner) -> Self {
        let own = value.clone();
        Self::with_mounted_value(
            move || {
                let purposes = own.purposes.iter();
                Local {
                    choosing: Signal::new(false),
                    switches: purposes.map(|one| Signal::new(one.needed)).collect(),
                }
            },
            move |local, context| value.build(local, &Theme::of(context)),
        )
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
