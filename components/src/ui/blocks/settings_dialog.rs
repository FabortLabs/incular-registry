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
