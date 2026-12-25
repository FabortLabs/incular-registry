# Account page

The page around a form to log in or sign up, and the parts of such forms.

```sh
cargo incular add blocks/account_page
```

- Works with incular 0.1.6
- Also adds: alert, button, pressable, theme

## ui/blocks/account_page.rs

```rust
//! The page around a form to log in or sign up, and the parts of such forms.

use super::super::{
    alert::{Alert, AlertVariant},
    button::{Button, ButtonVariant},
    pressable::Pressable,
    theme::{Theme, mix},
};
use incular::{
    config::StackFit,
    prelude::*,
    widgets::{ExcludeSemantics, IntrinsicHeight},
};
use std::rc::Rc;

/// How a form goes on after someone sent it. The app sets it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum AccountStatus {
    #[default]
    Ready,
    /// The answer is on its way: nothing can be sent.
    Busy,
    /// What went wrong, for people to read.
    Failed(String),
}

/// What is around a form.
#[derive(Clone, Default)]
pub enum AccountPanel {
    #[default]
    Card,
    /// Nothing.
    Plain,
    /// A card with a picture beside the form, where there is room for both.
    Picture(Widget),
}

type Icon = Rc<dyn Fn(Color) -> Widget>;
type Action = Rc<dyn Fn()>;

/// Another way to log in, such as an account at a big company.
#[derive(Clone)]
pub struct Provider {
    label: String,
    icon: Icon,
    on_press: Action,
}

impl Provider {
    /// `label` is what the button says or, when several share a row, its
    /// accessible name.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        icon: impl Fn(Color) -> Widget + 'static,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            icon: Rc::new(icon),
            on_press: Rc::new(on_press),
        }
    }

    fn button(&self, alone: bool, enabled: bool) -> Widget {
        let (icon, on_press) = (self.icon.clone(), self.on_press.clone());
        let button = if alone {
            Button::new(self.label.clone()).leading(move |color| icon(color))
        } else {
            Button::icon(self.label.clone(), move |color| icon(color))
        };
        button
            .variant(ButtonVariant::Outline)
            .enabled(enabled)
            .on_press(move || on_press())
            .into()
    }
}

/// The buttons of the providers: up to two under each other, more in a row of
/// icons.
#[must_use]
pub fn providers(providers: &[Provider], enabled: bool) -> Widget {
    let few = providers.len() < 3;
    let buttons = providers
        .iter()
        .map(|provider| provider.button(few, enabled));
    if few {
        return column(buttons.collect(), 12.0);
    }
    Row::new(buttons.map(Expanded::new)).spacing(12.0).into()
}

/// Words in the middle of a line, between two ways to do the same.
#[must_use]
pub fn or(theme: &Theme, words: &str) -> Widget {
    let line =
        || -> Widget { Expanded::new(Container::new().height(1.0).color(theme.border)).into() };
    let words = Text::new(words).style(Theme::small(theme.muted_foreground));
    Row::new([line(), words.into(), line()])
        .spacing(12.0)
        .into()
}

/// A question with the link that answers it, such as to the other form.
#[must_use]
pub fn ask(theme: &Theme, question: &str, answer: &str, on_press: Action) -> Widget {
    let question = Text::new(question).style(Theme::text(theme.muted_foreground));
    Wrap::new([question.into(), link(answer, on_press)])
        .alignment(WrapAlignment::Center)
        .cross_axis_alignment(WrapCrossAlignment::Center)
        .spacing(6.0)
        .into()
}

/// Underlined words to press.
#[must_use]
pub fn link(words: &str, on_press: Action) -> Widget {
    let text = words.to_owned();
    Pressable::new(words, move |theme, state| {
        let color = if state.hovered {
            theme.foreground
        } else {
            mix(theme.foreground, theme.muted_foreground, 40)
        };
        let style = Theme::text(color).decoration(TextDecoration::UNDERLINE);
        let text = Text::new(text.clone()).style(style);
        // High enough for a finger.
        Padding::new(EdgeInsets::symmetric(0.0, 2.0), text).into()
    })
    .radius(4.0)
    .semantics(|semantics| semantics.role(SemanticRole::Link))
    .on_press(move || on_press())
    .into()
}

/// The title of a form in the middle, with what to do under it.
#[must_use]
pub fn title(theme: &Theme, title: &str, description: Option<&str>) -> Widget {
    let style = Theme::title(theme.foreground)
        .font_size(20.0)
        .line_height_absolute(28.0);
    let title = Text::new(title).style(style).align(TextAlign::Center);
    let mut lines: Vec<Widget> = vec![Semantics::new(title).header(true).into()];
    lines.extend(description.map(|description| {
        Text::new(description)
            .style(Theme::text(theme.muted_foreground))
            .align(TextAlign::Center)
            .into()
    }));
    column(lines, 4.0)
}

/// Says what went wrong, if something did.
#[must_use]
pub fn failure(status: &AccountStatus) -> Option<Widget> {
    let AccountStatus::Failed(problem) = status else {
        return None;
    };
    let alert = Alert::new(problem.clone()).variant(AlertVariant::Destructive);
    Some(Semantics::new(alert).live_region(true).into())
}

/// The parts of a form under each other, in their panel. `under` is below it.
#[must_use]
pub fn form(
    theme: Theme,
    label: &str,
    panel: &AccountPanel,
    parts: Vec<Widget>,
    under: Option<&str>,
) -> Widget {
    /// The width of a form.
    const WIDTH: f32 = 384.0;
    let fields = column(parts, 20.0);
    let surface = move |content: Widget| {
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(content)
    };
    let padded = Padding::new(EdgeInsets::all(24.0), fields.clone());
    let (content, width): (Widget, f32) = match panel {
        AccountPanel::Plain => (fields, WIDTH),
        AccountPanel::Card => (surface(padded.into()).into(), WIDTH),
        AccountPanel::Picture(picture) => {
            let picture = picture.clone();
            let content = LayoutBuilder::new(move |_, constraints| {
                if constraints.max_width() < 1.5 * WIDTH {
                    return surface(padded.clone().into()).into();
                }
                let picture =
                    Stack::new([ExcludeSemantics::new(picture.clone())]).fit(StackFit::Expand);
                let both = Row::new([Expanded::new(padded.clone()), Expanded::new(picture)])
                    .cross_axis_alignment(CrossAxisAlignment::Stretch);
                let corner = Radius::circular(theme.radius + 3.0);
                let both = ClipRRect::new(BorderRadius::all(corner), IntrinsicHeight::new(both));
                surface(Padding::new(EdgeInsets::all(1.0), both).into()).into()
            });
            (content.into(), 2.0 * WIDTH)
        }
    };
    let mut parts = vec![content];
    parts.extend(under.map(|under| {
        Text::new(under)
            .style(Theme::small(theme.muted_foreground))
            .align(TextAlign::Center)
            .into()
    }));
    let form = ConstrainedBox::new(
        Constraints::new(0.0, width, 0.0, f32::INFINITY),
        column(parts, 16.0),
    );
    Semantics::new(form)
        .role(SemanticRole::Form)
        .label(label)
        .container(true)
        .explicit_child_nodes(true)
        .into()
}

/// Widgets as wide as each other, under each other.
#[must_use]
pub fn column(children: Vec<Widget>, spacing: f32) -> Widget {
    Column::new(children)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(spacing)
        .into()
}

/// A form in the middle of a page. It fills its parent, and is 700 high in one
/// that scrolls.
#[derive(Clone)]
pub struct AccountPage {
    form: Widget,
    brand: Option<Widget>,
    cover: Option<Widget>,
    muted: bool,
}

impl AccountPage {
    #[must_use]
    pub fn new(form: impl Into<Widget>) -> Self {
        Self {
            form: form.into(),
            brand: None,
            cover: None,
            muted: false,
        }
    }

    /// The name or the mark of the app: over the form, or in the corner when
    /// there is a cover.
    #[must_use]
    pub fn brand(mut self, brand: impl Into<Widget>) -> Self {
        self.brand = Some(brand.into());
        self
    }

    /// Fills the other half of a wide window, such as with a picture.
    #[must_use]
    pub fn cover(mut self, cover: impl Into<Widget>) -> Self {
        self.cover = Some(cover.into());
        self
    }

    /// Makes the page grey, for a card to stand out.
    #[must_use]
    pub fn muted(mut self) -> Self {
        self.muted = true;
        self
    }

    fn build(&self, theme: Theme) -> Widget {
        let color = if self.muted {
            theme.muted
        } else {
            theme.background
        };
        let covered = self.cover.is_some();
        let mut parts: Vec<Widget> = Vec::new();
        parts.extend(self.brand.clone().filter(|_| !covered));
        parts.push(self.form.clone());
        let form = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(24.0);
        // In a low window the form scrolls.
        let half = LayoutBuilder::new(move |_, constraints| {
            let page = Container::new()
                .constraints(Constraints::new(
                    0.0,
                    f32::INFINITY,
                    constraints.max_height(),
                    f32::INFINITY,
                ))
                .padding(EdgeInsets::all(24.0))
                .child(Center::new(form.clone()).height_factor(1.0));
            SingleChildScrollView::new(page).into()
        });
        let mut layers: Vec<Widget> = vec![half.into()];
        layers.extend(self.brand.clone().filter(|_| covered).map(|brand| {
            PositionedDirectional::new(brand)
                .top(24.0)
                .start(24.0)
                .into()
        }));
        let half: Widget = Stack::new(layers).fit(StackFit::Expand).into();
        let Some(cover) = self.cover.clone() else {
            return Container::new().color(color).child(half).into();
        };
        let page = LayoutBuilder::new(move |_, constraints| {
            if constraints.max_width() < 720.0 {
                return half.clone();
            }
            let cover = ExcludeSemantics::new(cover.clone());
            let cover = Stack::new([cover]).fit(StackFit::Expand);
            Row::new([Expanded::new(half.clone()), Expanded::new(cover)])
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .into()
        });
        Container::new().color(color).child(page).into()
    }
}

impl From<AccountPage> for Widget {
    fn from(value: AccountPage) -> Self {
        let page = Builder::new(move |context| value.build(Theme::of(context)));
        LimitedBox::new(page).max_height(700.0).into()
    }
}

// Adapted from shadcn/ui, <https://github.com/shadcn-ui/ui>, under the MIT License:
//
// Copyright (c) 2023 shadcn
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
