# Account menu

The user's own menu: who they are, how they are, and their other accounts.

```sh
cargo incular add kokonutui/account_menu
```

- Works with incular 0.1.6
- Also adds: avatar, focus_panel, icon, kokonutui/hold_button, popup, pressable, roving, roving_group, theme, theme_switcher

## Usage

```rust
use crate::ui::{
    kokonutui::account_menu::{Account, AccountMenu, Presence},
    theme_switcher::ThemeChoice,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let presence = Signal::new(Presence::Online);
            let said = Signal::new(String::new());
            (
                Signal::new(0),
                presence,
                Signal::new(ThemeChoice::System),
                said,
            )
        },
        |(current, presence, theme, said), _| {
            let accounts = [
                Account::new("Maya Chen", "maya@northside.com").plan("Pro"),
                Account::new("Northside Roasters", "team@northside.com").plan("Team"),
                Account::new("Maya at home", "maya@example.com"),
            ];
            let say = |text: &'static str| {
                let said = said.clone();
                move || {
                    said.set(text.into());
                }
            };
            let menu = AccountMenu::new(
                accounts,
                current.clone(),
                presence.clone(),
                theme.clone(),
                say("Signed out"),
            )
            .item("Profile", "", say("Profile"))
            .item("Settings", "Ctrl ,", say("Settings"))
            .item("Billing", "", say("Billing"))
            .on_add(say("Add an account"));
            Column::new([Widget::from(menu), Text::new(said.get()).into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(16.0)
                .into()
        },
    )
}
```

## ui/kokonutui/account_menu.rs

```rust
//! The user's own menu: who they are, how they are, and their other accounts.

use super::{
    super::{
        avatar::Avatar,
        focus_panel::focus_panel,
        icon::{Glyph, icon},
        popup::Popup,
        pressable::Pressable,
        roving::Direction,
        roving_group::{Choice, RovingGroup},
        theme::{Theme, hex, mix},
        theme_switcher::{ThemeChoice, ThemeSwitcher},
    },
    hold_button::HoldButton,
};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{AnimatedSize, BuildContext, ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Account {
    name: String,
    email: String,
    plan: Option<String>,
}

impl Account {
    #[must_use]
    pub fn new(name: impl Into<String>, email: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            email: email.into(),
            plan: None,
        }
    }

    /// Such as "Pro".
    #[must_use]
    pub fn plan(mut self, plan: impl Into<String>) -> Self {
        self.plan = Some(plan.into());
        self
    }
}

/// Whether the user wants to be spoken to.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Presence {
    #[default]
    Online,
    Away,
    Busy,
}

impl Presence {
    const ALL: [Self; 3] = [Self::Online, Self::Away, Self::Busy];

    const fn color(self) -> Color {
        match self {
            Self::Online => hex(0x0010_b981),
            Self::Away => hex(0x00fb_bf24),
            Self::Busy => hex(0x00ef_4444),
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Online => "Online",
            Self::Away => "Away",
            Self::Busy => "Busy",
        }
    }
}

#[derive(Clone)]
struct Item {
    label: String,
    value: String,
    on_select: Rc<dyn Fn()>,
}

/// Which account it is, the presence and the theme are signals you own.
#[derive(Clone)]
pub struct AccountMenu {
    accounts: Rc<[Account]>,
    current: Signal<usize>,
    presence: Signal<Presence>,
    theme: Signal<ThemeChoice>,
    items: Vec<Item>,
    on_add: Option<Rc<dyn Fn()>>,
    on_sign_out: Rc<dyn Fn()>,
}

struct Local {
    menu: MenuController,
    trigger: FocusNode,
    panel: FocusScopeNode,
    open: Signal<bool>,
    /// The other accounts are shown rather than the menu.
    switching: Signal<bool>,
}

impl Local {
    fn closing(&self) -> impl Fn() + Clone + 'static {
        let (menu, trigger) = (self.menu.clone(), self.trigger.clone());
        move || {
            menu.close();
            trigger.request_focus();
        }
    }
}

const WIDTH: f32 = 288.0;

impl AccountMenu {
    /// Signing out takes holding the button down, so that it does not happen
    /// by accident.
    #[must_use]
    pub fn new(
        accounts: impl IntoIterator<Item = Account>,
        current: Signal<usize>,
        presence: Signal<Presence>,
        theme: Signal<ThemeChoice>,
        on_sign_out: impl Fn() + 'static,
    ) -> Self {
        Self {
            accounts: accounts.into_iter().collect(),
            current,
            presence,
            theme,
            items: Vec::new(),
            on_add: None,
            on_sign_out: Rc::new(on_sign_out),
        }
    }

    /// Adds an entry. `value` is written quietly at its end, such as its
    /// shortcut; it can be empty.
    #[must_use]
    pub fn item(
        mut self,
        label: impl Into<String>,
        value: impl Into<String>,
        on_select: impl Fn() + 'static,
    ) -> Self {
        self.items.push(Item {
            label: label.into(),
            value: value.into(),
            on_select: Rc::new(on_select),
        });
        self
    }

    /// Without it no account can be added.
    #[must_use]
    pub fn on_add(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_add = Some(Rc::new(callback));
        self
    }

    fn trigger(&self, account: &Account, local: &Local) -> Pressable {
        const RADIUS: f32 = 14.0;
        let open = local.open.get();
        let (account, presence) = (account.clone(), self.presence.get());
        let (menu, switching) = (local.menu.clone(), local.switching.clone());
        Pressable::new(format!("Account: {}", account.name), move |theme, state| {
            let fill = if open || state.hovered {
                // Lighter than the avatar on it.
                mix(theme.card, theme.foreground, 2)
            } else {
                theme.card
            };
            let row = Row::new([
                portrait(&account, 32.0, Some(presence), fill),
                Expanded::new(names(&account, theme)).into(),
                icon(Glyph::ChevronDown, 16.0, theme.muted_foreground),
            ]);
            Container::new()
                .width(WIDTH - 48.0)
                .padding(EdgeInsets::symmetric(10.0, 8.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(RADIUS)),
                )
                .child(row.spacing(10.0))
                .into()
        })
        .radius(RADIUS)
        .focus_node(local.trigger.clone())
        .semantics(move |own| own.expanded(open))
        .on_press(move || {
            if menu.is_open() {
                menu.close();
            } else {
                switching.set(false);
                menu.open(None);
            }
        })
    }

    fn presences(&self, theme: &Theme) -> Widget {
        let current = self.presence.get();
        let choices = Presence::ALL.map(|presence| {
            let own = self.presence.clone();
            let control = move |on: bool| {
                Pressable::new(presence.name(), move |theme, state| {
                    let color = if on || state.hovered {
                        theme.popover_foreground
                    } else {
                        theme.muted_foreground
                    };
                    let light = if on {
                        presence.color()
                    } else {
                        mix(theme.popover, theme.muted_foreground, 45)
                    };
                    let text = Text::new(presence.name()).style(Theme::small(color));
                    Padding::new(
                        EdgeInsets::symmetric(6.0, 6.0),
                        Row::new([light_of(light, 8.0), text.into()])
                            .main_axis_size(MainAxisSize::Min)
                            .spacing(6.0),
                    )
                    .into()
                })
                .radius(8.0)
                .semantics(move |own| own.role(SemanticRole::Radio).checked(on))
            };
            Choice {
                enabled: true,
                control: Rc::new(control),
                on_select: Rc::new(move || {
                    own.set(presence);
                }),
            }
        });
        let picked = Presence::ALL.iter().position(|one| *one == current);
        let group = RovingGroup::new(Direction::Horizontal, choices, picked, |all| {
            Row::new(all).main_axis_size(MainAxisSize::Min).into()
        });
        let group = Semantics::new(Widget::from(group))
            .role(SemanticRole::RadioGroup)
            .label("Status")
            .explicit_child_nodes(true);
        setting("Status", group.into(), theme)
    }

    /// The account, the settings and what can be done.
    fn main(&self, account: &Account, local: &Local, theme: &Theme) -> Widget {
        let line = || {
            let line = Container::new().height(1.0).color(theme.border);
            Widget::from(Padding::new(EdgeInsets::symmetric(10.0, 6.0), line))
        };
        let mut who = vec![
            portrait(account, 40.0, Some(self.presence.get()), theme.popover),
            Expanded::new(names(account, theme)).into(),
        ];
        who.extend(account.plan.as_ref().map(|plan| {
            Container::new()
                .padding(EdgeInsets::symmetric(8.0, 2.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border_radius(BorderRadius::circular(10.0)),
                )
                .child(Text::new(plan.clone()).style(Theme::small(theme.muted_foreground)))
                .into()
        }));
        let who = Row::new(who).spacing(12.0);
        let mut parts = vec![
            Padding::new(EdgeInsets::only(10.0, 10.0, 10.0, 12.0), who).into(),
            self.presences(theme),
            setting(
                "Theme",
                ThemeSwitcher::new(self.theme.clone()).into(),
                theme,
            ),
            line(),
        ];
        parts.extend(self.items.iter().map(|item| {
            let (close, select) = (local.closing(), item.on_select.clone());
            entry(
                &item.label,
                None,
                Some(Tail::Text(item.value.clone())),
                move || {
                    close();
                    select();
                },
            )
        }));
        if self.accounts.len() > 1 || self.on_add.is_some() {
            let switching = local.switching.clone();
            let tail = Some(Tail::Glyph(Glyph::ChevronRight));
            parts.push(entry("Switch account", None, tail, move || {
                switching.set(true);
            }));
        }
        parts.push(line());
        let (close, sign_out) = (local.closing(), self.on_sign_out.clone());
        let hold = HoldButton::new("Hold to sign out", move || {
            close();
            sign_out();
        })
        .done("Signed out");
        parts.push(Padding::new(EdgeInsets::all(4.0), hold).into());
        Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }

    fn others(&self, local: &Local) -> Widget {
        let current = self.current.get();
        let back = local.switching.clone();
        let mut parts = vec![entry("Back", Some(Glyph::ChevronLeft), None, move || {
            back.set(false);
        })];
        parts.extend(self.accounts.iter().enumerate().map(|(index, account)| {
            let (own, back) = (self.current.clone(), local.switching.clone());
            let shown = account.clone();
            let on = index == current;
            Pressable::new(account.name.clone(), move |theme, state| {
                let mut row = vec![
                    portrait(&shown, 32.0, None, theme.popover),
                    Expanded::new(names(&shown, theme)).into(),
                ];
                if on {
                    row.push(icon(Glyph::Check, 16.0, theme.popover_foreground));
                }
                backed(Row::new(row).spacing(10.0), state.hovered, theme)
            })
            .radius(10.0)
            .semantics(move |own| own.role(SemanticRole::Radio).checked(on))
            .on_press(move || {
                own.set(index);
                back.set(false);
            })
            .into()
        }));
        parts.extend(self.on_add.clone().map(|add| {
            let close = local.closing();
            entry("Add account", Some(Glyph::Plus), None, move || {
                close();
                add();
            })
        }));
        Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }

    fn panel(&self, local: &Local, theme: &Theme) -> Widget {
        let switching = local.switching.get();
        let accounts = &self.accounts;
        let content = match accounts.get(self.current.get()) {
            Some(account) if !switching => self.main(account, local, theme),
            _ => self.others(local),
        };
        let (close, back) = (local.closing(), local.switching.clone());
        // Each page takes the keyboard as it comes.
        let content = focus_panel(local.panel.clone(), content, move || {
            if back.get_untracked() {
                back.set(false);
            } else {
                close();
            }
            true
        });
        let content = KeyedSubtree::new(ValueKey::new(switching), content);
        let content =
            AnimatedSize::new(Duration::from_millis(220), content).alignment(Alignment::TOP_CENTER);
        Container::new()
            .width(WIDTH)
            .padding(EdgeInsets::all(6.0))
            .decoration(
                theme
                    .popover_decoration()
                    .border_radius(BorderRadius::circular(16.0)),
            )
            .child(content)
            .into()
    }

    fn build(&self, local: &Rc<Local>, context: &BuildContext<'_>) -> Widget {
        let Some(account) = self.accounts.get(self.current.get()) else {
            return SizedBox::shrink().into();
        };
        let (value, state) = (self.clone(), local.clone());
        let (opened, closed) = (local.open.clone(), local.open.clone());
        Popup::new(
            local.menu.clone(),
            self.trigger(account, local),
            move |context| value.panel(&state, &Theme::of(context)),
        )
        .on_open(move || {
            opened.set(true);
        })
        .on_close(move || {
            closed.set(false);
        })
        .build(context)
    }
}

fn light_of(color: Color, size: f32) -> Widget {
    Container::new()
        .width(size)
        .height(size)
        .decoration(
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(size / 2.0)),
        )
        .into()
}

/// The avatar, with a light at its edge that is cut out of what is `under` it.
fn portrait(account: &Account, size: f32, presence: Option<Presence>, under: Color) -> Widget {
    let mut layers = vec![Widget::from(Avatar::new(account.name.clone()).size(size))];
    layers.extend(presence.map(|presence| {
        let light = Container::new()
            .padding(EdgeInsets::all(2.0))
            .decoration(
                BoxDecoration::new()
                    .color(under)
                    .border_radius(BorderRadius::circular(7.0)),
            )
            .child(light_of(presence.color(), 9.0));
        Positioned::new(light).right(-2.0).bottom(-2.0).into()
    }));
    let all = Stack::new(layers).clip_behavior(Clip::None);
    ExcludeSemantics::new(all).into()
}

fn names(account: &Account, theme: &Theme) -> Widget {
    let line = |text: &str, style| {
        Text::new(text)
            .style(style)
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis)
    };
    Column::new([
        line(&account.name, Theme::label(theme.popover_foreground)),
        line(&account.email, Theme::small(theme.muted_foreground)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .into()
}

fn setting(name: &str, control: Widget, theme: &Theme) -> Widget {
    let name = Text::new(name).style(Theme::text(theme.muted_foreground));
    let row = Row::new([Widget::from(Expanded::new(name)), control]);
    Container::new()
        .height(44.0)
        .padding(EdgeInsets::only(10.0, 0.0, 4.0, 0.0))
        .child(row)
        .into()
}

/// What is at the end of an entry.
#[derive(Clone)]
enum Tail {
    Text(String),
    Glyph(Glyph),
}

fn entry(
    label: &str,
    glyph: Option<Glyph>,
    tail: Option<Tail>,
    on_press: impl Fn() + 'static,
) -> Widget {
    let shown = label.to_owned();
    Pressable::new(label, move |theme, state| {
        let quiet = theme.muted_foreground;
        let mut row: Vec<Widget> = Vec::new();
        row.extend(glyph.map(|glyph| icon(glyph, 16.0, quiet)));
        let label = Text::new(shown.clone()).style(Theme::text(theme.popover_foreground));
        row.push(Expanded::new(label).into());
        row.extend(tail.clone().map(|tail| match tail {
            Tail::Text(text) => Text::new(text).style(Theme::small(quiet)).into(),
            Tail::Glyph(glyph) => icon(glyph, 16.0, quiet),
        }));
        backed(Row::new(row).spacing(10.0), state.hovered, theme)
    })
    .radius(10.0)
    .on_press(on_press)
    .into()
}

fn backed(child: impl Into<Widget>, hovered: bool, theme: &Theme) -> Widget {
    let fill = if hovered {
        theme.accent
    } else {
        Color::TRANSPARENT
    };
    Container::new()
        .padding(EdgeInsets::symmetric(10.0, 8.0))
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border_radius(BorderRadius::circular(10.0)),
        )
        .child(child)
        .into()
}

impl From<AccountMenu> for Widget {
    fn from(value: AccountMenu) -> Self {
        Self::with_mounted_value_and_deactivate(
            || {
                Rc::new(Local {
                    menu: MenuController::new(),
                    trigger: FocusNode::new(),
                    panel: FocusScopeNode::new(),
                    open: Signal::new(false),
                    switching: Signal::new(false),
                })
            },
            move |local, context| value.build(local, context),
            |local| local.menu.close(),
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
