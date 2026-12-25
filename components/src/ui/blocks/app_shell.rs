//! The frame of an app: a sidebar, a bar with the way to the page, and the
//! page.

use super::super::{
    scroll_area::ScrollArea,
    separator::Separator,
    sidebar::{Sidebar, SidebarLayout, SidebarSide, SidebarState, sidebar_trigger},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

type Build = Rc<dyn Fn() -> Sidebar>;

/// It fills its parent, and is 600 high in one that scrolls.
#[derive(Clone)]
pub struct AppShell {
    state: SidebarState,
    sidebar: Build,
    page: Widget,
    trail: Option<Widget>,
    actions: Option<Widget>,
    aside: Option<(SidebarState, Build)>,
    banner: Option<Widget>,
    fills: bool,
    narrow: f32,
}

impl AppShell {
    /// `sidebar` runs again when a signal that it reads changes. The page
    /// scrolls when it is higher than the window.
    #[must_use]
    pub fn new(
        state: SidebarState,
        sidebar: impl Fn() -> Sidebar + 'static,
        page: impl Into<Widget>,
    ) -> Self {
        Self {
            state,
            sidebar: Rc::new(sidebar),
            page: page.into(),
            trail: None,
            actions: None,
            aside: None,
            banner: None,
            fills: false,
            narrow: 640.0,
        }
    }

    /// Says where people are, such as a `Breadcrumb`.
    #[must_use]
    pub fn trail(mut self, trail: impl Into<Widget>) -> Self {
        self.trail = Some(trail.into());
        self
    }

    /// Controls at the end of the bar.
    #[must_use]
    pub fn actions(mut self, actions: impl Into<Widget>) -> Self {
        self.actions = Some(actions.into());
        self
    }

    /// Another sidebar, on the other side of the page.
    #[must_use]
    pub fn aside(mut self, state: SidebarState, aside: impl Fn() -> Sidebar + 'static) -> Self {
        self.aside = Some((state, Rc::new(aside)));
        self
    }

    /// Puts the bar over the sidebars too, with `brand` at its start.
    #[must_use]
    pub fn banner(mut self, brand: impl Into<Widget>) -> Self {
        self.banner = Some(brand.into());
        self
    }

    /// Gives the page the room there is, for one that scrolls by itself.
    #[must_use]
    pub fn fills(mut self) -> Self {
        self.fills = true;
        self
    }

    /// The width below which the sidebar covers the page. Defaults to 640.
    #[must_use]
    pub fn narrow_below(mut self, width: f32) -> Self {
        self.narrow = width;
        self
    }

    fn bar(&self, theme: &Theme) -> Widget {
        let line = || SizedBox::new().height(16.0).child(Separator::vertical());
        let mut parts: Vec<Widget> = vec![sidebar_trigger(&self.state).into(), line().into()];
        if let Some(brand) = &self.banner {
            parts.push(brand.clone());
            parts.push(line().into());
        }
        let trail = self.trail.clone();
        parts.push(Expanded::new(trail.unwrap_or_else(|| SizedBox::shrink().into())).into());
        parts.extend(self.actions.clone());
        parts.extend(
            self.aside
                .as_ref()
                .map(|(state, _)| sidebar_trigger(state).into()),
        );
        let bar = Container::new()
            .height(56.0)
            .padding(EdgeInsets::symmetric(12.0, 0.0))
            .child(Row::new(parts).spacing(8.0));
        let line = Container::new().height(1.0).color(theme.border);
        Column::new([bar, line])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let page = Semantics::new(if self.fills {
            self.page.clone()
        } else {
            let page = Padding::new(EdgeInsets::all(16.0), self.page.clone());
            ScrollArea::new(page).into()
        })
        .role(SemanticRole::Main)
        .container(true)
        .explicit_child_nodes(true);
        let under = |bar: Widget, rest: Widget| -> Widget {
            Column::new([bar, Expanded::new(rest).into()])
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .into()
        };
        let layout = |state: &SidebarState, sidebar: &Build, side, page| {
            let sidebar = sidebar.clone();
            SidebarLayout::new(state.clone(), move || sidebar().side(side), page)
                .narrow_below(self.narrow)
        };
        let mut page: Widget = page.into();
        if self.banner.is_none() {
            page = under(self.bar(theme), page);
        }
        if let Some((state, aside)) = &self.aside {
            page = layout(state, aside, SidebarSide::End, page).into();
        }
        let page = layout(&self.state, &self.sidebar, SidebarSide::Start, page).into();
        if self.banner.is_none() {
            return page;
        }
        let page = under(self.bar(theme), page);
        LimitedBox::new(Container::new().color(theme.background).child(page))
            .max_height(600.0)
            .into()
    }
}

impl From<AppShell> for Widget {
    fn from(value: AppShell) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
