# Settings dialog

Settings in a dialog, with a list of their pages beside them.

```sh
cargo incular add blocks/settings_dialog
```

- Works with incular 0.1.6
- Also adds: button, icon, modal, scroll_area, select, sidebar_items, theme

## Usage

```rust
use crate::ui::{
    blocks::settings_dialog::{SettingsDialog, SettingsPage},
    button::{Button, ButtonVariant},
    icons::lucide, radio_group::{Radio, RadioGroup},
    switch::Switch, theme::Theme, vector::{Vector, vector},
};
use incular::{prelude::*, widgets::ExcludeSemantics};

fn page(title: &str, icon: Vector, content: impl Fn() -> Widget + 'static) -> SettingsPage {
    SettingsPage::new(title, move |color| vector(icon, 16.0, color), content)
}

fn switches(switches: &[(&'static str, Signal<bool>)]) -> Widget {
    let rows = switches.iter().map(|(label, on)| {
        let (label, on) = (*label, on.clone());
        Builder::new(move |context| {
            let style = Theme::text(Theme::of(context).foreground);
            // The switch says it to assistive technology.
            let text = ExcludeSemantics::new(Text::new(label).style(style));
            let switch = Switch::new(label, on.clone());
            Row::new([Expanded::new(text).into(), Widget::from(switch)]).into()
        })
    });
    Column::new(rows)
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let show = open.clone();
    let [mail, push, sound, motion, contrast, visible] =
        [true, true, false, false, false, true].map(Signal::new);
    let look = Signal::new(Some("system"));
    let pages = [
        page("Notifications", lucide::BELL, move || {
            switches(&[
                ("Send me emails", mail.clone()),
                ("Show notifications", push.clone()),
                ("Play a sound", sound.clone()),
            ])
        }),
        page("Appearance", lucide::PALETTE, move || {
            let looks = [
                ("system", "As the system"),
                ("light", "Light"),
                ("dark", "Dark"),
            ];
            let looks = looks.map(|(value, label)| Radio::new(value, label));
            RadioGroup::new("Theme", look.clone(), looks).into()
        }),
        page("Accessibility", lucide::EYE, move || {
            switches(&[
                ("Less motion", motion.clone()),
                ("More contrast", contrast.clone()),
            ])
        }),
        page("Privacy", lucide::LOCK, move || {
            switches(&[("Others can see when I am here", visible.clone())])
        }),
    ];
    let button = Button::new("Settings")
        .variant(ButtonVariant::Outline)
        .on_press(move || {
            show.set(true);
        });
    let dialog = SettingsDialog::new(open, pages);
    Column::new([Widget::from(button), dialog.into()])
        .main_axis_size(MainAxisSize::Min)
        .into()
}
```

Its icons: `cargo incular add icons/lucide/bell icons/lucide/eye icons/lucide/lock icons/lucide/palette`

## ui/blocks/settings_dialog.rs

```rust
//! Settings in a dialog, with a list of their pages beside them.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    modal::Modal,
    scroll_area::ScrollArea,
    select::{Select, SelectOption},
    sidebar_items::{INSET, SidebarItem, SidebarSection, fill},
    theme::Theme,
};
use incular::{prelude::*, widgets::KeyedSubtree};
use std::rc::Rc;

/// One page of settings.
#[derive(Clone)]
pub struct SettingsPage {
    title: String,
    icon: Rc<dyn Fn(Color) -> Widget>,
    content: Rc<dyn Fn() -> Widget>,
}

impl SettingsPage {
    /// The icon is 16 wide. `content` runs when the page is shown.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        icon: impl Fn(Color) -> Widget + 'static,
        content: impl Fn() -> Widget + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            icon: Rc::new(icon),
            content: Rc::new(content),
        }
    }
}

/// Put it anywhere in the page. It shows while `open` is true.
#[derive(Clone)]
pub struct SettingsDialog {
    open: Signal<bool>,
    pages: Rc<[SettingsPage]>,
}

const TITLE: &str = "Settings";

impl SettingsDialog {
    #[must_use]
    pub fn new(open: Signal<bool>, pages: impl IntoIterator<Item = SettingsPage>) -> Self {
        Self {
            open,
            pages: pages.into_iter().collect(),
        }
    }

    /// The list of pages at the side.
    fn list(&self, theme: &Theme, page: &Signal<Option<usize>>) -> Widget {
        let shown = page.get().unwrap_or_default();
        let items = self.pages.iter().enumerate().map(|(index, entry)| {
            let (page, icon) = (page.clone(), entry.icon.clone());
            SidebarItem::new(entry.title.clone())
                .icon(move |color| icon(color))
                .active(index == shown)
                .on_press(move || {
                    page.set(Some(index));
                })
        });
        let list = SidebarSection::new(items).title(TITLE).build(theme, false);
        let list = Semantics::new(ScrollArea::new(list))
            .role(SemanticRole::Navigation)
            .label("Pages of settings")
            .container(true)
            .explicit_child_nodes(true);
        Container::new()
            .width(208.0)
            .color(fill(theme))
            .child(list)
            .into()
    }

    /// The pages in a field, where there is no room for a list.
    fn field(&self, page: &Signal<Option<usize>>) -> Widget {
        let options = self.pages.iter().enumerate();
        let options = options.map(|(index, page)| SelectOption::new(index, page.title.clone()));
        Select::new("Page of settings", page.clone(), options).into()
    }

    fn build(&self, theme: Theme, page: &Signal<Option<usize>>, window: Size) -> Widget {
        let width = 760.0_f32.min(2.0_f32.mul_add(-16.0, window.width));
        let height = 500.0_f32.min(2.0_f32.mul_add(-16.0, window.height));
        let wide = width >= 560.0;
        let open = self.open.clone();
        let close = Button::icon("Close", |color| icon(Glyph::Close, 16.0, color))
            .variant(ButtonVariant::Ghost)
            .on_press(move || {
                open.set(false);
            });
        let entry = self.pages.get(page.get().unwrap_or_default());
        let title: Widget = if wide {
            let title = entry.map_or_default(|entry| entry.title.clone());
            let title = Text::new(title).style(Theme::title(theme.foreground));
            Semantics::new(title).header(true).into()
        } else {
            self.field(page)
        };
        let bar = Row::new([Expanded::new(title).into(), Widget::from(close)]).spacing(INSET);
        let bar = Padding::new(EdgeInsetsDirectional::only(20.0, 12.0, 12.0, 8.0), bar);
        let content = entry.map_or_else(|| SizedBox::shrink().into(), |entry| (entry.content)());
        let content = Padding::new(EdgeInsetsDirectional::only(20.0, 8.0, 20.0, 20.0), content);
        // Each page starts at its top.
        let content = KeyedSubtree::new(ValueKey::new(page.get()), ScrollArea::new(content));
        let page_of = Column::new([bar.into(), Widget::from(Expanded::new(content))])
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let mut parts: Vec<Widget> = Vec::new();
        if wide {
            parts.push(self.list(&theme, page));
        }
        parts.push(Expanded::new(page_of).into());
        let both = Row::new(parts).cross_axis_alignment(CrossAxisAlignment::Stretch);
        let corner = Radius::circular(theme.radius + 4.0);
        Container::new()
            .width(width)
            .height(height)
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::all(corner))
                    .box_shadow(Theme::elevation()),
            )
            .child(ClipRRect::new(BorderRadius::all(corner), both))
            .into()
    }
}

impl From<SettingsDialog> for Widget {
    fn from(value: SettingsDialog) -> Self {
        Self::with_mounted_value(
            || Signal::new(Some(0)),
            move |page, _| {
                let (dialog, page) = (value.clone(), page.clone());
                Modal::new(TITLE, value.open.clone(), move |context, window| {
                    let (dialog, page) = (dialog.clone(), page.clone());
                    let theme = Theme::of(context);
                    Builder::new(move |_| dialog.build(theme, &page, window)).into()
                })
                .into()
            },
        )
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
