# Stack panel

Settings in pages that slide over each other, as on a phone.

```sh
cargo incular add kokonutui/stack_panel
```

- Works with incular 0.1.6
- Also adds: focus_panel, icon, motion, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::stack_panel::{StackPage, StackPanel, StackRow, StackSection};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            (
                Signal::new("System".to_owned()),
                Signal::new(true),
                Signal::new(false),
            )
        },
        |(look, sound, weekly), _| {
            let choice = |name: &str| StackRow::picks(name, look.clone());
            let pages = [
                StackPage::new(
                    "settings",
                    "Settings",
                    [
                        StackSection::new([
                            StackRow::opens("Account", "account").detail("Maya Chen"),
                            StackRow::opens("Appearance", "look").detail(look.get()),
                            StackRow::opens("Notifications", "news"),
                        ]),
                        StackSection::new([StackRow::text("Version").detail("4.2")]),
                    ],
                ),
                StackPage::new(
                    "account",
                    "Account",
                    [
                        StackSection::new([
                            StackRow::text("Name").detail("Maya Chen"),
                            StackRow::text("Email").detail("maya@example.com"),
                        ]),
                        StackSection::new([StackRow::destroys("Delete account", || {})])
                            .footer("Your projects are deleted too."),
                    ],
                ),
                StackPage::new(
                    "look",
                    "Appearance",
                    [StackSection::new(["Light", "Dark", "System"].map(choice)).title("Theme")],
                ),
                StackPage::new(
                    "news",
                    "Notifications",
                    [StackSection::new([
                        StackRow::switch("Sounds", sound.clone()),
                        StackRow::switch("Weekly summary", weekly.clone()),
                    ])],
                ),
            ];
            StackPanel::new(pages).into()
        },
    )
}
```

## ui/kokonutui/stack_panel.rs

```rust
//! Settings in pages that slide over each other, as on a phone.

use super::super::{
    focus_panel::{focus_panel, focused_last},
    icon::{Glyph, icon},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{AnimatedSize, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

/// What happens when a row is pressed, or what is at its end.
#[derive(Clone)]
enum RowKind {
    Text,
    Opens(String),
    Switch(Signal<bool>),
    Picks(Signal<String>),
    Acts(Rc<dyn Fn()>, bool),
}

/// One line of a page.
#[derive(Clone)]
pub struct StackRow {
    label: String,
    detail: Option<String>,
    kind: RowKind,
}

impl StackRow {
    fn of(label: impl Into<String>, kind: RowKind) -> Self {
        Self {
            label: label.into(),
            detail: None,
            kind,
        }
    }

    /// Something to read, with a [`Self::detail`].
    #[must_use]
    pub fn text(label: impl Into<String>) -> Self {
        Self::of(label, RowKind::Text)
    }

    /// Opens the page with the name `page`.
    #[must_use]
    pub fn opens(label: impl Into<String>, page: impl Into<String>) -> Self {
        Self::of(label, RowKind::Opens(page.into()))
    }

    #[must_use]
    pub fn switch(label: impl Into<String>, on: Signal<bool>) -> Self {
        Self::of(label, RowKind::Switch(on))
    }

    /// One of several choices: `picked` becomes the label.
    #[must_use]
    pub fn picks(label: impl Into<String>, picked: Signal<String>) -> Self {
        Self::of(label, RowKind::Picks(picked))
    }

    #[must_use]
    pub fn acts(label: impl Into<String>, act: impl Fn() + 'static) -> Self {
        Self::of(label, RowKind::Acts(Rc::new(act), false))
    }

    /// Like [`Self::acts`], for what cannot be undone.
    #[must_use]
    pub fn destroys(label: impl Into<String>, act: impl Fn() + 'static) -> Self {
        Self::of(label, RowKind::Acts(Rc::new(act), true))
    }

    /// Quiet text at the end, such as the current choice.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// What is at the end of the row.
    fn end(&self, theme: &Theme) -> Option<Widget> {
        let quiet = theme.muted_foreground;
        match &self.kind {
            RowKind::Opens(_) => Some(icon(Glyph::ChevronRight, 14.0, quiet)),
            RowKind::Picks(picked) => {
                (picked.get() == self.label).then(|| icon(Glyph::Check, 16.0, theme.foreground))
            }
            RowKind::Switch(on) => Some(knob(theme, on.get())),
            RowKind::Text | RowKind::Acts(..) => None,
        }
    }

    fn build(&self, theme: &Theme, pages: &Pages) -> Widget {
        const HEIGHT: f32 = 44.0;
        let own = self.clone();
        let look = move |theme: &Theme, fill: Color| -> Widget {
            let color = match own.kind {
                RowKind::Acts(_, true) => theme.destructive_text(),
                _ => theme.foreground,
            };
            let label = Text::new(own.label.clone())
                .style(Theme::text(color))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let detail = own.detail.clone().map(|detail| {
                Text::new(detail)
                    .style(Theme::text(theme.muted_foreground))
                    .into()
            });
            let parts = [Some(Expanded::new(label).into()), detail, own.end(theme)];
            Container::new()
                .height(HEIGHT)
                .color(fill)
                .padding(EdgeInsets::symmetric(14.0, 0.0))
                .child(Row::new(parts.into_iter().flatten()).spacing(8.0))
                .into()
        };
        if matches!(self.kind, RowKind::Text) {
            return look(theme, Color::TRANSPARENT);
        }
        let (kind, pages, label) = (self.kind.clone(), pages.clone(), self.label.clone());
        let on_press = move || match &kind {
            RowKind::Text => {}
            RowKind::Opens(page) => pages.open(page),
            RowKind::Switch(on) => on.update(|on| *on = !*on),
            RowKind::Picks(picked) => {
                picked.set(label.clone());
            }
            RowKind::Acts(act, _) => act(),
        };
        let name = self.detail.as_ref().map_or_else(
            || self.label.clone(),
            |detail| format!("{}, {detail}", self.label),
        );
        let kind = self.kind.clone();
        let label = self.label.clone();
        Pressable::new(name, move |theme, state| {
            look(
                theme,
                if state.hovered {
                    theme.accent
                } else {
                    Color::TRANSPARENT
                },
            )
        })
        .semantics(move |row| match &kind {
            RowKind::Switch(on) => row.role(SemanticRole::Switch).toggled(on.get()),
            RowKind::Picks(picked) => row.role(SemanticRole::Radio).checked(picked.get() == label),
            _ => row,
        })
        .on_press(on_press)
        .into()
    }
}

fn knob(theme: &Theme, on: bool) -> Widget {
    let place = if on { 1.0_f32 } else { 0.0 };
    let (off, lit, thumb) = (theme.input, theme.primary, theme.background);
    glide(
        place,
        place,
        Duration::from_millis(160),
        move |place: f32| {
            let thumb = Container::new().width(16.0).height(16.0).decoration(
                BoxDecoration::new()
                    .color(thumb)
                    .border_radius(BorderRadius::circular(8.0)),
            );
            Container::new()
                .width(34.0)
                .height(20.0)
                .padding(EdgeInsets::only(place.mul_add(14.0, 2.0), 2.0, 0.0, 2.0))
                .alignment(Alignment::CENTER_LEFT)
                .decoration(
                    BoxDecoration::new()
                        .color(off.lerp_unclamped(lit, place))
                        .border_radius(BorderRadius::circular(10.0)),
                )
                .child(thumb)
                .into()
        },
    )
}

/// Rows in one box, with a line above and a line below.
#[derive(Clone, Default)]
pub struct StackSection {
    title: Option<String>,
    rows: Vec<StackRow>,
    footer: Option<String>,
}

impl StackSection {
    #[must_use]
    pub fn new(rows: impl IntoIterator<Item = StackRow>) -> Self {
        Self {
            rows: rows.into_iter().collect(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Small print below the rows.
    #[must_use]
    pub fn footer(mut self, footer: impl Into<String>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    fn build(&self, theme: &Theme, pages: &Pages) -> Widget {
        let small = |text: &String| -> Widget {
            let text = Text::new(text.clone()).style(Theme::small(theme.muted_foreground));
            Padding::new(EdgeInsets::symmetric(14.0, 0.0), text).into()
        };
        let mut rows: Vec<Widget> = Vec::new();
        for row in &self.rows {
            if !rows.is_empty() {
                let line = Container::new().height(1.0).color(theme.border);
                rows.push(Padding::new(EdgeInsets::only(14.0, 0.0, 0.0, 0.0), line).into());
            }
            rows.push(row.build(theme, pages));
        }
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let rows = Container::new().color(theme.background).child(rows);
        let rows = Container::new()
            .foreground_decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(ClipRRect::new(12.0, rows))
            .into();
        let parts = [
            self.title.as_ref().map(small),
            Some(rows),
            self.footer.as_ref().map(small),
        ];
        Column::new(parts.into_iter().flatten())
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0)
            .into()
    }
}

/// A page, which rows open by its `name`.
#[derive(Clone)]
pub struct StackPage {
    name: String,
    title: String,
    sections: Vec<StackSection>,
}

impl StackPage {
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        title: impl Into<String>,
        sections: impl IntoIterator<Item = StackSection>,
    ) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            sections: sections.into_iter().collect(),
        }
    }
}

/// The pages that are open, from the first to the one in view.
#[derive(Clone)]
struct Pages {
    open: Signal<Vec<String>>,
    /// Goes up with every page that opens or closes, and whether it opened.
    turn: Signal<(u32, bool)>,
}

impl Pages {
    fn turned(&self, opened: bool) {
        self.turn.update(|(turn, way)| {
            *turn = turn.wrapping_add(1);
            *way = opened;
        });
    }

    fn open(&self, page: &str) {
        self.open.update(|open| open.push(page.to_owned()));
        self.turned(true);
    }

    fn back(&self) -> bool {
        if self.open.get_untracked().is_empty() {
            return false;
        }
        self.open.update(|open| {
            open.pop();
        });
        self.turned(false);
        true
    }
}

/// The first page is open at first. Escape goes back.
#[derive(Clone)]
pub struct StackPanel {
    pages: Rc<[StackPage]>,
}

impl StackPanel {
    #[must_use]
    pub fn new(pages: impl IntoIterator<Item = StackPage>) -> Self {
        Self {
            pages: pages.into_iter().collect(),
        }
    }

    fn page(&self, name: Option<&String>) -> Option<&StackPage> {
        let named = name.and_then(|name| self.pages.iter().find(|page| page.name == *name));
        named.or_else(|| self.pages.first())
    }

    fn header(&self, theme: &Theme, pages: &Pages, title: &str) -> Widget {
        let open = pages.open.get();
        let title = Text::new(title)
            .style(Theme::title(theme.foreground).font_size(15.0))
            .max_lines(Some(1));
        let title = Semantics::new(title).header(true).live_region(true);
        let mut layers: Vec<Widget> = vec![Center::new(title).into()];
        if let Some((_, before)) = open.split_last() {
            let last = self.page(before.last()).map(|page| page.title.clone());
            let name = last.unwrap_or_default();
            let (words, back) = (name.clone(), pages.clone());
            let button = Pressable::new(format!("Back to {name}"), move |theme, state| {
                let color = if state.hovered {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                let parts = [
                    icon(Glyph::ChevronLeft, 16.0, color),
                    Text::new(words.clone()).style(Theme::text(color)).into(),
                ];
                let parts = Row::new(parts)
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(2.0);
                Container::new()
                    .height(32.0)
                    .padding(EdgeInsets::only(4.0, 0.0, 8.0, 0.0))
                    .child(parts)
                    .into()
            })
            .radius(8.0)
            .on_press(move || {
                back.back();
            });
            layers.push(Align::new(Alignment::CENTER_LEFT, focused_last(button)).into());
        }
        SizedBox::new()
            .height(40.0)
            .child(Stack::new(layers).fit(incular::config::StackFit::Expand))
            .into()
    }

    fn build(&self, pages: &Pages, theme: &Theme) -> Widget {
        const WIDTH: f32 = 340.0;
        let open = pages.open.get();
        let Some(page) = self.page(open.last()) else {
            return SizedBox::new().into();
        };
        let sections = page
            .sections
            .iter()
            .map(|section| section.build(theme, pages));
        let sections = Column::new(sections)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(16.0);
        let (turn, opened) = pages.turn.get();
        // A page that opens comes from the right, and one below from the left.
        let from = match (turn, opened) {
            (0, _) => 0.0,
            (_, true) => 1.0,
            (_, false) => -1.0,
        };
        let sections = Widget::from(sections);
        let sliding = glide(from, 0.0, Duration::from_millis(280), move |place: f32| {
            let moved = FractionalTranslation::new(Offset::new(place, 0.0), sections.clone());
            Opacity::new(place.abs().mul_add(-0.6, 1.0), moved).into()
        });
        let all = Column::new([
            self.header(theme, pages, &page.title),
            ClipRect::new(sliding).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(8.0);
        let all = if turn == 0 {
            all.into()
        } else {
            // The keyboard goes on in the page that opens.
            let (all, back) = (Widget::from(all), pages.clone());
            Widget::with_mounted_value(FocusScopeNode::new, move |scope, _| {
                let back = back.clone();
                focus_panel(scope.clone(), all.clone(), move || back.back())
            })
        };
        let all = AnimatedSize::new(
            Duration::from_millis(280),
            KeyedSubtree::new(ValueKey::new(turn), all),
        )
        .alignment(Alignment::TOP_CENTER);
        Container::new()
            .width(WIDTH)
            .padding(EdgeInsets::all(12.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(18.0)),
            )
            .child(all)
            .into()
    }
}

impl From<StackPanel> for Widget {
    fn from(value: StackPanel) -> Self {
        Self::with_mounted_value(
            || Pages {
                open: Signal::new(Vec::new()),
                turn: Signal::new((0, true)),
            },
            move |pages, context| value.build(pages, &Theme::of(context)),
        )
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
