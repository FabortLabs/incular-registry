//! The servers that bring tools, and which of them still need something.

use super::super::{
    badge::{Badge, BadgeVariant},
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    pressable::Pressable,
    theme::{Theme, hex},
    toolui::panel::{fact, panel, stack},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Link {
    Connected,
    Connecting,
    /// Somebody has to sign in first.
    Locked,
    Failed,
}

impl Link {
    const fn name(self) -> &'static str {
        match self {
            Self::Connected => "Connected",
            Self::Connecting => "Connecting",
            Self::Locked => "Sign in",
            Self::Failed => "Failed",
        }
    }

    fn color(self) -> Color {
        hex(match self {
            Self::Connected => 0x0010_b981,
            Self::Connecting => 0x003b_82f6,
            Self::Locked => 0x00f5_9e0b,
            Self::Failed => 0x00ef_4444,
        })
    }
}

#[derive(Clone, Debug)]
pub struct Server {
    name: String,
    address: String,
    link: Link,
    tools: Vec<String>,
}

impl Server {
    /// `address` is where it is, such as a command or a URL.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        address: impl Into<String>,
        link: Link,
        tools: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            name: name.into(),
            address: address.into(),
            link,
            tools: tools.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Clone)]
pub struct ServerList {
    servers: Vec<Server>,
    open: Signal<Option<usize>>,
    on_connect: Rc<dyn Fn(usize)>,
}

impl ServerList {
    /// `on_connect` gets the index of a server to sign in to, or to try again.
    #[must_use]
    pub fn new(
        servers: impl IntoIterator<Item = Server>,
        open: Signal<Option<usize>>,
        on_connect: impl Fn(usize) + 'static,
    ) -> Self {
        Self {
            servers: servers.into_iter().collect(),
            open,
            on_connect: Rc::new(on_connect),
        }
    }

    fn row(&self, index: usize, server: &Server, open: bool) -> Widget {
        let (own, signal) = (server.clone(), self.open.clone());
        let said = said(server);
        Pressable::new(server.name.clone(), move |theme, state| {
            let turned = if open {
                Glyph::ChevronDown
            } else {
                Glyph::ChevronRight
            };
            let dot = Container::new().width(8.0).height(8.0).decoration(
                BoxDecoration::new()
                    .color(own.link.color())
                    .border_radius(BorderRadius::circular(4.0)),
            );
            let name = Text::new(own.name.clone()).style(Theme::label(theme.card_foreground));
            let fill = if state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            let words = Text::new(said_short(&own)).style(Theme::small(theme.muted_foreground));
            let line = Row::new([
                icon(turned, 14.0, theme.muted_foreground),
                Expanded::new(name).into(),
                words.into(),
                Widget::from(dot),
            ])
            .spacing(8.0);
            Container::new()
                .padding(EdgeInsets::symmetric(8.0, 8.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(line)
                .into()
        })
        .semantics(move |semantics| semantics.expanded(open).description(said.clone()))
        .on_press(move || {
            signal.set((!open).then_some(index));
        })
        .into()
    }

    fn more(&self, index: usize, server: &Server, theme: &Theme) -> Widget {
        let tools = server
            .tools
            .iter()
            .map(|tool| Badge::new(tool.clone()).variant(BadgeVariant::Secondary));
        let tools = Wrap::new(tools).spacing(6.0).run_spacing(6.0);
        let action = match server.link {
            Link::Locked => Some("Sign in"),
            Link::Failed => Some("Try again"),
            Link::Connected | Link::Connecting => None,
        };
        let action = action.map(|label| {
            let on_connect = Rc::clone(&self.on_connect);
            let button = Button::new(label)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small)
                .on_press(move || on_connect(index));
            Align::new(Alignment::CENTER_LEFT, button)
                .height_factor(1.0)
                .into()
        });
        let tools = (!server.tools.is_empty()).then(|| tools.into());
        let parts = std::iter::once(fact(theme, "Address", &server.address));
        Container::new()
            .padding(EdgeInsets::only(30.0, 4.0, 8.0, 10.0))
            .child(stack(parts.chain(tools).chain(action), 10.0))
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let there = |server: &&Server| server.link == Link::Connected;
        let there = self.servers.iter().filter(there).count();
        let title = Text::new("Servers").style(Theme::label(theme.card_foreground));
        let count = format!("{there} of {} connected", self.servers.len());
        let count = Text::new(count).style(Theme::small(theme.muted_foreground));
        let head = Row::new([Widget::from(Expanded::new(title)), count.into()]);
        let chosen = self.open.get();
        let rows = self.servers.iter().enumerate().map(|(index, server)| {
            let open = chosen == Some(index);
            let more = open.then(|| self.more(index, server, theme));
            let row = std::iter::once(self.row(index, server, open));
            stack(row.chain(more), 0.0)
        });
        panel(
            theme,
            "Servers",
            stack([head.into(), stack(rows, 2.0)], 10.0),
        )
    }
}

fn said_short(server: &Server) -> String {
    match (server.link, server.tools.len()) {
        (Link::Connected, 1) => "1 tool".to_owned(),
        (Link::Connected, count) => format!("{count} tools"),
        (link, _) => link.name().to_owned(),
    }
}

fn said(server: &Server) -> String {
    match server.link {
        Link::Connected => format!("Connected, {}", said_short(server)),
        link => link.name().to_owned(),
    }
}

impl From<ServerList> for Widget {
    fn from(value: ServerList) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from assistant-ui, <https://github.com/assistant-ui/assistant-ui>, under the MIT License:
//
// Copyright (c) 2026 AgentbaseAI Inc.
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
