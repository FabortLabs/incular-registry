# Inbox

Messages in a list that can be searched, with the open one beside it.

```sh
cargo incular add blocks/inbox
```

- Works with incular 0.1.6
- Also adds: button, empty, icon, input, pressable, scroll_area, switch, theme

## Usage

```rust
use crate::ui::{
    avatar::Avatar, blocks::{app_shell::AppShell, inbox::{Inbox, Mail}},
    breadcrumb::Breadcrumb, icons::lucide,
    sidebar::{Sidebar, SidebarCollapse, SidebarState},
    sidebar_items::{SidebarItem, SidebarSection, SidebarTile},
    theme::Theme, vector::vector,
};
use incular::prelude::*;

/// Who wrote, about what, when, and what.
const MAILS: [[&str; 4]; 6] = [
    [
        "Grace Hopper",
        "The meeting tomorrow",
        "9:34",
        "We meet at ten in the small room. Bring what you have of the plan, even if it is not finished.",
    ],
    [
        "Alan Turing",
        "Re: The new layout",
        "8:12",
        "I like the second one. The first is prettier, but I could not find the search.",
    ],
    [
        "Katherine Johnson",
        "The numbers for May",
        "Yesterday",
        "They are in the shared folder. Two of them surprised me, so I counted twice.",
    ],
    [
        "Edsger Dijkstra",
        "A shorter way",
        "Yesterday",
        "There is a path that avoids both bridges. I drew it on the back of the map.",
    ],
    [
        "Barbara Liskov",
        "Lunch on Friday?",
        "Monday",
        "The place at the corner is open again. I would book a table for four.",
    ],
    [
        "Donald Knuth",
        "A mistake on page 112",
        "Monday",
        "It is only a comma, but it changes what the sentence says.",
    ],
];

fn message(index: usize) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let [from, subject, date, text] = MAILS[index % MAILS.len()];
        let who = Column::new([
            Text::new(from).style(Theme::label(theme.foreground)),
            Text::new(date).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let who = Row::new([Avatar::new(from).into(), Widget::from(who)]).spacing(12.0);
        Column::new([
            Text::new(subject)
                .style(Theme::title(theme.foreground))
                .into(),
            Widget::from(who),
            Text::new(text).style(Theme::text(theme.foreground)).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(20.0)
        .into()
    })
    .into()
}

pub fn preview() -> Widget {
    let mails = MAILS.iter().enumerate();
    let mails = mails.map(|(index, [from, subject, date, start])| Mail {
        from: (*from).into(),
        subject: (*subject).into(),
        date: (*date).into(),
        start: (*start).into(),
        unread: index < 2,
    });
    let inbox = Inbox::new("Inbox", mails, Signal::new(Some(0)), message);
    let sidebar = || {
        let folder = |label: &str, icon| {
            SidebarItem::new(label).icon(move |color| vector(icon, 16.0, color))
        };
        let folders = [
            folder("Inbox", lucide::INBOX).active(true).badge("2"),
            folder("Drafts", lucide::FILE),
            folder("Sent", lucide::SEND),
            folder("Archive", lucide::ARCHIVE),
            folder("Bin", lucide::TRASH),
        ];
        Sidebar::new("Folders", [SidebarSection::new(folders)])
            .collapse(SidebarCollapse::Icons)
            .footer(
                SidebarTile::new("Ada Lovelace", Avatar::new("Ada Lovelace").size(32.0))
                    .subtitle("ada@example.com"),
            )
    };
    AppShell::new(SidebarState::new(false), sidebar, inbox)
        .trail(Breadcrumb::new("Path", "Inbox").link("Mail", || {}))
        .fills()
        .into()
}
```

Its icons: `cargo incular add icons/lucide/archive icons/lucide/file icons/lucide/inbox icons/lucide/send icons/lucide/trash`

## ui/blocks/inbox.rs

```rust
//! Messages in a list that can be searched, with the open one beside it.

use super::super::{
    button::{Button, ButtonVariant},
    empty::Empty,
    icon::{Glyph, icon},
    input::Input,
    pressable::{Interaction, Pressable},
    scroll_area::ScrollArea,
    switch::Switch,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, KeyedSubtree},
};
use std::rc::Rc;

/// What the list shows of a message.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Mail {
    pub from: String,
    pub subject: String,
    /// When it came, such as `9:34` or `Yesterday`.
    pub date: String,
    /// How it begins.
    pub start: String,
    pub unread: bool,
}

impl Mail {
    /// Whether `query` is in it, however it is written.
    fn has(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        [&self.from, &self.subject, &self.start]
            .iter()
            .any(|text| text.to_lowercase().contains(&query))
    }
}

/// It fills its parent, and is 600 high in one that scrolls. In a narrow one
/// the open message covers the list.
#[derive(Clone)]
pub struct Inbox {
    title: String,
    mails: Rc<[Mail]>,
    selected: Signal<Option<usize>>,
    message: Rc<dyn Fn(usize) -> Widget>,
}

impl Inbox {
    /// `title` is the name of the folder. `selected` is the message that is
    /// open, and `message` draws it.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        mails: impl IntoIterator<Item = Mail>,
        selected: Signal<Option<usize>>,
        message: impl Fn(usize) -> Widget + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            mails: mails.into_iter().collect(),
            selected,
            message: Rc::new(message),
        }
    }

    fn row(&self, index: usize, mail: &Mail) -> Widget {
        let mut label = format!("{}, {}, {}", mail.from, mail.subject, mail.date);
        if mail.unread {
            label.push_str(", unread");
        }
        let (mail, signal) = (mail.clone(), self.selected.clone());
        let selected = self.selected.get() == Some(index);
        Pressable::new(label, move |theme, state| {
            draw(&mail, theme, selected, state)
        })
        .radius(0.0)
        .semantics(move |semantics| semantics.selected(selected))
        .on_press(move || {
            signal.set(Some(index));
        })
        .into()
    }

    fn list(&self, theme: &Theme, local: &Local) -> Widget {
        let title = Text::new(self.title.clone()).style(Theme::title(theme.foreground));
        let top = Row::new([
            Expanded::new(Semantics::new(title).header(true)).into(),
            // The switch has the same name for assistive technology.
            ExcludeSemantics::new(Text::new("Unread").style(Theme::small(theme.muted_foreground)))
                .into(),
            Widget::from(Switch::new("Unread", local.unread.clone())),
        ])
        .spacing(8.0);
        let query = local.query.clone();
        let search = Input::new("Search the messages", local.search.clone())
            .placeholder("Search")
            .on_change(move |text| {
                query.set(text);
            });
        let top = Column::new([top.into(), Widget::from(search)])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        let (query, unread) = (local.query.get(), local.unread.get());
        let mut rows: Vec<Widget> = self
            .mails
            .iter()
            .enumerate()
            .filter(|(_, mail)| mail.has(&query) && (mail.unread || !unread))
            .map(|(index, mail)| self.row(index, mail))
            .collect();
        if rows.is_empty() {
            rows.push(Empty::new("Nothing here").into());
        }
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Column::new([
            Padding::new(EdgeInsets::all(16.0), top).into(),
            Container::new().height(1.0).color(theme.border).into(),
            Widget::from(Expanded::new(ScrollArea::new(rows))),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .into()
    }

    fn open(&self, index: usize) -> Widget {
        let message = Padding::new(EdgeInsets::all(24.0), (self.message)(index));
        // Each starts at its top.
        KeyedSubtree::new(ValueKey::new(index), ScrollArea::new(message)).into()
    }

    /// The list, or the open message with a way back.
    fn one(&self, theme: &Theme, local: &Local) -> Widget {
        let Some(index) = self.selected.get() else {
            return self.list(theme, local);
        };
        let selected = self.selected.clone();
        let back = Button::new(self.title.clone())
            .variant(ButtonVariant::Ghost)
            .leading(|color| icon(Glyph::ChevronLeft, 16.0, color))
            .on_press(move || {
                selected.set(None);
            });
        let back = Align::new(AlignmentDirectional::CENTER_START, back).height_factor(1.0);
        Column::new([
            Padding::new(EdgeInsets::all(8.0), back).into(),
            Widget::from(Expanded::new(self.open(index))),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .into()
    }

    fn both(&self, theme: &Theme, local: &Local) -> Widget {
        const LIST: f32 = 320.0;
        let open = self.selected.get().map_or_else(
            || {
                let hint =
                    Empty::new("Nothing is open").description("Choose a message to read it.");
                Center::new(hint).into()
            },
            |index| self.open(index),
        );
        Row::new([
            SizedBox::new()
                .width(LIST)
                .child(self.list(theme, local))
                .into(),
            Container::new().width(1.0).color(theme.border).into(),
            Widget::from(Expanded::new(open)),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .into()
    }
}

fn draw(mail: &Mail, theme: &Theme, selected: bool, state: Interaction) -> Widget {
    let fill = if selected || state.hovered || state.pressed {
        theme.accent
    } else {
        Color::TRANSPARENT
    };
    let strong = |style: TextStyle| {
        if mail.unread {
            style.font_weight(FontWeight::SEMI_BOLD)
        } else {
            style
        }
    };
    let line = |text: &str, style: TextStyle, lines: usize| {
        Text::new(text)
            .style(style)
            .max_lines(Some(lines))
            .overflow(TextOverflow::Ellipsis)
    };
    let from = line(&mail.from, strong(Theme::text(theme.foreground)), 1);
    let date = line(&mail.date, Theme::small(theme.muted_foreground), 1);
    let first = Row::new([Expanded::new(from).into(), Widget::from(date)]).spacing(8.0);
    let lines = Column::new([
        first.into(),
        line(&mail.subject, strong(Theme::text(theme.foreground)), 1).into(),
        Widget::from(line(&mail.start, Theme::small(theme.muted_foreground), 2)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Stretch)
    .spacing(4.0);
    let border = BorderDirectional::only(
        BorderSide::NONE,
        BorderSide::NONE,
        BorderSide::NONE,
        BorderSide::new(theme.border, 1.0, BorderStyle::Solid),
    );
    Container::new()
        .padding(EdgeInsets::symmetric(16.0, 12.0))
        .decoration(BoxDecoration::new().color(fill).directional_border(border))
        .child(lines)
        .into()
}

struct Local {
    search: TextEditingController,
    query: Signal<String>,
    unread: Signal<bool>,
}

impl From<Inbox> for Widget {
    fn from(value: Inbox) -> Self {
        let inbox = Self::with_mounted_value(
            || {
                Rc::new(Local {
                    search: TextEditingController::new(),
                    query: Signal::new(String::new()),
                    unread: Signal::new(false),
                })
            },
            move |local, context| {
                let (value, local, theme) = (value.clone(), local.clone(), Theme::of(context));
                LayoutBuilder::new(move |_, constraints| {
                    if constraints.max_width() < 640.0 {
                        value.one(&theme, &local)
                    } else {
                        value.both(&theme, &local)
                    }
                })
                .into()
            },
        );
        LimitedBox::new(inbox).max_height(600.0).into()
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
