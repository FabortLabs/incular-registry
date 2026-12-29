# Command stack

A command palette with pages: some commands open more commands.

```sh
cargo incular add diceui/command_stack
```

- Works with incular 0.1.6
- Also adds: input, option_list, pressable, theme

## Usage

```rust
use crate::ui::{
    diceui::command_stack::{CommandPage, CommandStack},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new("Nothing yet".to_owned()),
        |done, context| {
            let theme = Theme::of(context);
            let say = |text: &str| {
                let (done, text) = (done.clone(), text.to_owned());
                move || {
                    done.set(text.clone());
                }
            };
            let home = CommandPage::new("Home", "What do you need?")
                .group("Projects")
                .open("Search projects…", "Projects")
                .command("Create new project…", say("Create a project"))
                .hint("Ctrl N")
                .group("Teams")
                .open("Search teams…", "Teams")
                .command("Invite teammates…", say("Invite teammates"));
            let projects = [
                "Marketing website",
                "Mobile app",
                "Design system",
                "Billing",
            ]
            .into_iter()
            .fold(
                CommandPage::new("Projects", "Search projects"),
                |page, name| page.command(name, say(name)),
            );
            let teams = ["Design", "Engineering", "Product"]
                .into_iter()
                .fold(CommandPage::new("Teams", "Search teams"), |page, name| {
                    page.command(name, say(name))
                });
            let stack = CommandStack::new([home, projects, teams]);
            let stack = SizedBox::new().width(400.0).child(stack);
            let done = Text::new(done.get()).style(Theme::small(theme.muted_foreground));
            let all = Column::new([Widget::from(stack), done.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(12.0);
            SizedBox::new()
                .height(330.0)
                .child(Align::new(Alignment::TOP_CENTER, all))
                .into()
        },
    )
}
```

## ui/diceui/command_stack.rs

```rust
//! A command palette with pages: some commands open more commands.

use super::super::{
    input::Input,
    option_list::{ListOption, OptionList, OptionListState},
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
enum Does {
    Run(Rc<dyn Fn()>),
    /// Opens the page of this name.
    Open(String),
}

#[derive(Clone)]
struct Entry {
    label: String,
    group: Option<String>,
    hint: Option<String>,
    does: Does,
}

/// Commands that are shown together.
#[derive(Clone)]
pub struct CommandPage {
    name: String,
    placeholder: String,
    group: Option<String>,
    entries: Vec<Entry>,
    loading: bool,
}

impl CommandPage {
    /// `name` is shown in the way back, and is what other pages open it by.
    #[must_use]
    pub fn new(name: impl Into<String>, placeholder: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            placeholder: placeholder.into(),
            group: None,
            entries: Vec::new(),
            loading: false,
        }
    }

    /// The commands after this are under a heading.
    #[must_use]
    pub fn group(mut self, heading: impl Into<String>) -> Self {
        self.group = Some(heading.into());
        self
    }

    fn entry(mut self, label: String, does: Does) -> Self {
        self.entries.push(Entry {
            label,
            group: self.group.clone(),
            hint: None,
            does,
        });
        self
    }

    #[must_use]
    pub fn command(self, label: impl Into<String>, run: impl Fn() + 'static) -> Self {
        self.entry(label.into(), Does::Run(Rc::new(run)))
    }

    /// A command that opens the page `name`.
    #[must_use]
    pub fn open(self, label: impl Into<String>, name: impl Into<String>) -> Self {
        self.entry(label.into(), Does::Open(name.into()))
    }

    /// Drawn at the end of the last command, such as its shortcut.
    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        if let Some(entry) = self.entries.last_mut() {
            entry.hint = Some(hint.into());
        }
        self
    }

    /// Says that its commands are still to come.
    #[must_use]
    pub const fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
}

/// The first page is shown first. Backspace in an empty field goes a page
/// back, as do the names above it.
#[derive(Clone)]
pub struct CommandStack {
    pages: Rc<[CommandPage]>,
    on_page: Rc<dyn Fn(&str)>,
}

#[derive(Clone)]
struct Local {
    query: TextEditingController,
    list: OptionListState,
    /// The pages that are open, but for the first.
    open: Signal<Vec<String>>,
}

impl CommandStack {
    #[must_use]
    pub fn new(pages: impl IntoIterator<Item = CommandPage>) -> Self {
        Self {
            pages: pages.into_iter().collect(),
            on_page: Rc::new(|_| {}),
        }
    }

    /// Called with the name of a page that opens, to load what is on it.
    #[must_use]
    pub fn on_page(mut self, on_page: impl Fn(&str) + 'static) -> Self {
        self.on_page = Rc::new(on_page);
        self
    }

    /// The names of the pages from the first to the shown one, each a way
    /// back to it.
    fn trail(&self, local: &Local, theme: &Theme) -> Widget {
        let open = local.open.get();
        let first = self.pages.first().map(|page| page.name.clone());
        let names: Vec<_> = first.into_iter().chain(open).collect();
        let last = names.len().saturating_sub(1);
        let names = names.into_iter().enumerate().flat_map(|(depth, name)| {
            let local = local.clone();
            let shown = name.clone();
            let crumb = Pressable::new(format!("Back to {name}"), move |theme, state| {
                let here = depth == last;
                let color = if here || state.hovered {
                    theme.popover_foreground
                } else {
                    theme.muted_foreground
                };
                let name = Text::new(shown.clone()).style(Theme::small(color));
                let crumb = Container::new()
                    .height(24.0)
                    .padding(EdgeInsets::symmetric(8.0, 4.0))
                    .decoration(
                        BoxDecoration::new()
                            .color(theme.secondary)
                            .border_radius(BorderRadius::circular(6.0)),
                    )
                    .child(name);
                ExcludeSemantics::new(crumb).into()
            })
            .radius(6.0)
            .on_press(move || {
                let mut open = local.open.get_untracked();
                open.truncate(depth);
                local.show(open);
            });
            let between = Text::new("/").style(Theme::small(theme.muted_foreground));
            let between = ExcludeSemantics::new(between);
            let between = (depth > 0).then(|| Widget::from(between));
            between.into_iter().chain([crumb.into()])
        });
        let names = Row::new(names)
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
        Padding::new(EdgeInsets::only(12.0, 10.0, 12.0, 0.0), names).into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let open = local.open.get();
        let page = open.last().map_or_else(
            || self.pages.first(),
            |name| self.pages.iter().find(|page| page.name == *name),
        );
        let Some(page) = page else {
            return SizedBox::shrink().into();
        };
        let options = page.entries.iter().map(|entry| {
            let (local, stack, does) = (local.clone(), self.clone(), entry.does.clone());
            let option = ListOption::new(entry.label.clone(), move || match &does {
                Does::Run(run) => run(),
                Does::Open(name) => {
                    let mut open = local.open.get_untracked();
                    open.push(name.clone());
                    local.show(open);
                    (stack.on_page)(name);
                }
            });
            let more = matches!(entry.does, Does::Open(_)).then(|| "›".to_owned());
            ListOption {
                group: entry.group.clone(),
                hint: entry.hint.clone().or(more),
                ..option
            }
        });
        let empty = if page.loading {
            "Loading…"
        } else {
            "No results found."
        };
        let list = OptionList::new(options, &local.query.text(), local.list.clone()).empty(empty);
        let (keys, state, back) = (list.clone(), local.list.clone(), local.clone());
        let search = Input::new(page.placeholder.clone(), local.query.clone())
            .placeholder(page.placeholder.clone())
            .on_change(move |_| state.highlight(Some(0)))
            .on_key(move |event| {
                let mut open = back.open.get_untracked();
                if event.code == Code::Backspace
                    && back.query.text().is_empty()
                    && open.pop().is_some()
                {
                    back.show(open);
                    return true;
                }
                keys.on_search_key(event)
            });
        let label = page.name.clone();
        let mut parts = Vec::new();
        if !open.is_empty() {
            parts.push(self.trail(local, theme));
        }
        parts.push(Padding::new(EdgeInsets::all(8.0), search).into());
        parts.push(Container::new().height(1.0).color(theme.border).into());
        parts.push(list.view(&label, theme));
        let all = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let panel = Container::new()
            .decoration(theme.popover_decoration())
            .child(all);
        AnimatedSize::new(Duration::from_millis(160), panel).into()
    }
}

impl Local {
    /// Goes to other pages, with an empty search.
    fn show(&self, open: Vec<String>) {
        self.query.clear();
        self.list.highlight(Some(0));
        self.open.set(open);
    }
}

impl From<CommandStack> for Widget {
    fn from(value: CommandStack) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Local {
                query: TextEditingController::new(),
                list: OptionListState::at_first(),
                open: Signal::new(Vec::new()),
            },
            move |local, context| value.build(local, &Theme::of(context)),
            |_| {},
        )
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
