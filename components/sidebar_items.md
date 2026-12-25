# Sidebar items

What is in a sidebar: sections of items, and tall tiles above and below.

```sh
cargo incular add sidebar_items
```

- Works with incular 0.1.6
- Also adds: button, icon, list_popup, menu, popup, pressable, skeleton, theme, tooltip

## ui/sidebar_items.rs

```rust
//! What is in a sidebar: sections of items, and tall tiles above and below.

use super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    list_popup::{ListPopup, ListRow},
    menu::{Menu, MenuEntry},
    popup::PopupAlign,
    pressable::{Interaction, Pressable},
    skeleton::Skeleton,
    theme::{Theme, mix},
    tooltip::Tooltip,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// The space around the rows.
pub const INSET: f32 = 8.0;

type Icon = Rc<dyn Fn(Color) -> Widget>;
type Action = Rc<dyn Fn()>;

/// One place to go to, or a heading over more of them.
#[derive(Clone)]
pub struct SidebarItem {
    label: String,
    icon: Option<Icon>,
    badge: Option<String>,
    active: bool,
    small: bool,
    on_press: Option<Action>,
    menu: Vec<MenuEntry>,
    children: Option<(Signal<bool>, Vec<Self>)>,
    opens: Vec<MenuEntry>,
}

impl SidebarItem {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            badge: None,
            active: false,
            small: false,
            on_press: None,
            menu: Vec::new(),
            children: None,
            opens: Vec::new(),
        }
    }

    /// An icon before the label, 16 wide. It is all that shows of the item in
    /// a sidebar folded to icons.
    #[must_use]
    pub fn icon(mut self, icon: impl Fn(Color) -> Widget + 'static) -> Self {
        self.icon = Some(Rc::new(icon));
        self
    }

    /// Short text at the end, such as how many are unread.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Marks the page that is on show.
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// A lower row with smaller text, for what matters less.
    #[must_use]
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    #[must_use]
    pub fn on_press(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(callback));
        self
    }

    /// What else can be done with it, in a menu at the end of the row.
    #[must_use]
    pub fn menu(mut self, entries: impl IntoIterator<Item = impl Into<MenuEntry>>) -> Self {
        self.menu = entries.into_iter().map(Into::into).collect();
        self
    }

    /// Makes the whole row open a menu, in place of going somewhere.
    #[must_use]
    pub fn opens(mut self, entries: impl IntoIterator<Item = impl Into<MenuEntry>>) -> Self {
        self.opens = entries.into_iter().map(Into::into).collect();
        self
    }

    /// Items under this one, which it shows while `open` is true. Pressing it
    /// changes that.
    #[must_use]
    pub fn children(
        mut self,
        open: Signal<bool>,
        children: impl IntoIterator<Item = Self>,
    ) -> Self {
        self.children = Some((open, children.into_iter().collect()));
        self
    }

    fn draw(&self, theme: &Theme, folded: bool, state: Interaction) -> Widget {
        let strong = self.active || state.hovered || state.pressed;
        let fill = if strong {
            mix(fill(theme), theme.foreground, 7)
        } else {
            Color::TRANSPARENT
        };
        let color = theme.foreground;
        let mut style = if self.small {
            Theme::small(color)
        } else {
            Theme::text(color)
        };
        if self.active {
            style = style.font_weight(FontWeight::MEDIUM);
        }
        let mut parts: Vec<Widget> = Vec::new();
        parts.extend(self.icon.as_ref().map(|icon| icon(color)));
        parts.push(
            Expanded::new(
                Text::new(self.label.clone())
                    .style(style)
                    .max_lines(Some(1))
                    .overflow(if folded {
                        TextOverflow::Clip
                    } else {
                        TextOverflow::Ellipsis
                    }),
            )
            .into(),
        );
        if !folded {
            parts.extend(self.badge.clone().map(|badge| {
                let style = Theme::small(theme.foreground).font_weight(FontWeight::MEDIUM);
                Text::new(badge).style(style).into()
            }));
            if !self.opens.is_empty() {
                parts.push(icon(Glyph::ChevronDown, 16.0, theme.muted_foreground));
            }
            parts.extend(self.children.as_ref().map(|(open, _)| {
                let glyph = if open.get() {
                    Glyph::ChevronDown
                } else {
                    Glyph::ChevronRight
                };
                icon(glyph, 16.0, theme.muted_foreground)
            }));
        }
        Container::new()
            .height(if self.small { 28.0 } else { 32.0 })
            .padding(EdgeInsets::symmetric(8.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(theme.radius - 2.0)),
            )
            .child(Row::new(parts).spacing(if folded { 0.0 } else { 8.0 }))
            .into()
    }

    fn row(&self, folded: bool) -> Widget {
        let label = with(&self.label, self.badge.as_deref());
        let item = self.clone();
        if !self.opens.is_empty() {
            let rows: Vec<ListRow> = self.opens.iter().cloned().map(ListRow::from).collect();
            return ListPopup::new(
                move |_| {
                    let item = item.clone();
                    Pressable::new(label.clone(), move |theme, state| {
                        item.draw(theme, folded, state)
                    })
                },
                rows,
            )
            .into();
        }
        let mut row = Pressable::new(label, move |theme, state| item.draw(theme, folded, state));
        let active = self.active;
        row = match &self.children {
            Some((open, _)) => {
                let (open, signal) = (open.get(), open.clone());
                row.semantics(move |semantics| semantics.expanded(open))
                    .on_press(move || {
                        signal.set(!open);
                    })
            }
            None => {
                row.semantics(move |semantics| semantics.role(SemanticRole::Link).selected(active))
            }
        };
        if let Some(on_press) = self.on_press.clone() {
            row = row.on_press(move || on_press());
        }
        if folded {
            return Tooltip::new(self.label.clone(), row).into();
        }
        if self.menu.is_empty() {
            return row.into();
        }
        let more = Button::icon(format!("More for {}", self.label), |color| {
            icon(Glyph::Ellipsis, 16.0, color)
        })
        .variant(ButtonVariant::Ghost);
        Row::new([
            Expanded::new(row).into(),
            Widget::from(Menu::new(more, self.menu.iter().cloned()).align(PopupAlign::End)),
        ])
        .into()
    }

    fn build(&self, theme: &Theme, folded: bool) -> Widget {
        let row = self.row(folded);
        let Some((open, children)) = &self.children else {
            return row;
        };
        if folded || !open.get() {
            return row;
        }
        let children = children.iter().map(|child| child.build(theme, false));
        // Beside a line under the middle of the icon.
        let children = Container::new()
            .margin(EdgeInsetsDirectional::only(15.5, 2.0, 0.0, 2.0))
            .padding(EdgeInsetsDirectional::only(8.0, 0.0, 0.0, 0.0))
            .decoration(
                BoxDecoration::new().directional_border(BorderDirectional::only(
                    BorderSide::NONE,
                    BorderSide::new(theme.border, 1.0, BorderStyle::Solid),
                    BorderSide::NONE,
                    BorderSide::NONE,
                )),
            )
            .child(rows(children.collect()));
        rows(vec![row, children.into()])
    }
}

/// Items under a heading.
#[derive(Clone)]
pub struct SidebarSection {
    title: Option<String>,
    open: Option<Signal<bool>>,
    action: Option<(String, Icon, Action)>,
    content: Content,
}

#[derive(Clone)]
enum Content {
    Items(Vec<SidebarItem>),
    Loading(u8),
    Other(Rc<dyn Fn(bool) -> Widget>),
}

impl SidebarSection {
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = SidebarItem>) -> Self {
        Self::with(Content::Items(items.into_iter().collect()))
    }

    /// The shape of `rows` items, while they load.
    #[must_use]
    pub fn loading(rows: u8) -> Self {
        Self::with(Content::Loading(rows))
    }

    /// Something else, such as a calendar. `content` is told whether the
    /// sidebar shows only icons.
    #[must_use]
    pub fn other(content: impl Fn(bool) -> Widget + 'static) -> Self {
        Self::with(Content::Other(Rc::new(content)))
    }

    fn with(content: Content) -> Self {
        Self {
            title: None,
            open: None,
            action: None,
            content,
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Lets a press on the title hide and show what is under it.
    #[must_use]
    pub fn folding(mut self, open: Signal<bool>) -> Self {
        self.open = Some(open);
        self
    }

    /// A button beside the title, such as one to add an item.
    #[must_use]
    pub fn action(
        mut self,
        label: impl Into<String>,
        icon: impl Fn(Color) -> Widget + 'static,
        on_press: impl Fn() + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(icon), Rc::new(on_press)));
        self
    }

    fn heading(&self, theme: &Theme, title: &str) -> Widget {
        fn text(title: &str, color: Color) -> Text {
            let style = Theme::small(color).font_weight(FontWeight::MEDIUM);
            Text::new(title).style(style)
        }
        let Some(signal) = self.open.clone() else {
            let title = text(title, theme.muted_foreground);
            return Semantics::new(title).header(true).into();
        };
        let (open, drawn) = (signal.get(), title.to_owned());
        Pressable::new(title, move |theme, state| {
            let color = if state.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let glyph = if open {
                Glyph::ChevronDown
            } else {
                Glyph::ChevronRight
            };
            let row = Row::new([
                Expanded::new(text(&drawn, color)).into(),
                icon(glyph, 16.0, color),
            ]);
            Container::new()
                .height(28.0)
                .padding(EdgeInsetsDirectional::only(0.0, 0.0, 4.0, 0.0))
                .child(row)
                .into()
        })
        .semantics(move |semantics| semantics.expanded(open))
        .on_press(move || {
            signal.set(!open);
        })
        .into()
    }

    /// The section, or what shows of it when the sidebar is `folded` to icons.
    #[must_use]
    pub fn build(&self, theme: &Theme, folded: bool) -> Widget {
        let content = match &self.content {
            Content::Items(items) => {
                rows(items.iter().map(|item| item.build(theme, folded)).collect())
            }
            Content::Loading(count) => rows((0..*count).map(loading).collect()),
            Content::Other(content) => content(folded),
        };
        let mut parts: Vec<Widget> = Vec::new();
        if !folded && let Some(title) = &self.title {
            let mut heading: Vec<Widget> = vec![Expanded::new(self.heading(theme, title)).into()];
            heading.extend(self.action.clone().map(|(label, icon, on_press)| {
                small_button(&label, move |color| icon(color))
                    .on_press(move || on_press())
                    .into()
            }));
            parts.push(
                Container::new()
                    .height(32.0)
                    .padding(EdgeInsetsDirectional::only(8.0, 0.0, 4.0, 0.0))
                    .child(Row::new(heading))
                    .into(),
            );
        }
        let open = self.open.as_ref().is_none_or(Signal::get);
        if open || folded {
            parts.push(content);
        }
        let section = Padding::new(EdgeInsets::all(INSET), rows(parts));
        match &self.title {
            None => section.into(),
            Some(title) => Semantics::new(section)
                .role(SemanticRole::Group)
                .label(title.clone())
                .container(true)
                .explicit_child_nodes(true)
                .into(),
        }
    }
}

/// The words that assistive technology reads as one name.
fn with(name: &str, rest: Option<&str>) -> String {
    rest.map_or_else(|| name.to_owned(), |rest| format!("{name}, {rest}"))
}

fn small_button(label: &str, icon: impl Fn(Color) -> Widget + 'static) -> Pressable {
    Pressable::new(label, move |theme, state| {
        let fill = if state.hovered {
            mix(fill(theme), theme.foreground, 7)
        } else {
            Color::TRANSPARENT
        };
        Container::new()
            .width(24.0)
            .height(24.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(theme.radius - 2.0)),
            )
            .child(icon(theme.foreground))
            .into()
    })
}

fn loading(index: u8) -> Widget {
    // Different lengths, as labels have.
    let width = [120.0, 88.0, 144.0, 104.0][usize::from(index % 4)];
    let row = Row::new([
        Widget::from(Skeleton::new(16.0).width(16.0)),
        Flexible::new(Skeleton::new(14.0).width(width)).into(),
    ])
    .spacing(8.0);
    Container::new()
        .height(32.0)
        .padding(EdgeInsets::symmetric(8.0, 0.0))
        .child(row)
        .into()
}

fn rows(children: Vec<Widget>) -> Widget {
    Column::new(children)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(2.0)
        .into()
}

/// The background, a little off the page's.
#[must_use]
pub fn fill(theme: &Theme) -> Color {
    mix(theme.background, theme.muted, 50)
}

/// A tall row for the top or the bottom: the workspace, or who is signed in.
/// With a menu it opens that.
#[derive(Clone)]
pub struct SidebarTile {
    title: String,
    subtitle: Option<String>,
    media: Widget,
    menu: Vec<MenuEntry>,
}

impl SidebarTile {
    /// `media` is a picture or an icon in a box, 32 by 32.
    #[must_use]
    pub fn new(title: impl Into<String>, media: impl Into<Widget>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            media: media.into(),
            menu: Vec::new(),
        }
    }

    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    #[must_use]
    pub fn menu(mut self, entries: impl IntoIterator<Item = impl Into<MenuEntry>>) -> Self {
        self.menu = entries.into_iter().map(Into::into).collect();
        self
    }

    fn draw(&self, theme: &Theme, state: Interaction) -> Widget {
        let text = |text: &str, style: TextStyle| -> Widget {
            Text::new(text)
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
                .into()
        };
        let mut lines = vec![text(&self.title, Theme::label(theme.foreground))];
        if let Some(subtitle) = &self.subtitle {
            lines.push(text(subtitle, Theme::small(theme.muted_foreground)));
        }
        let lines = Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let menu = !self.menu.is_empty();
        let media = self.media.clone();
        let (title, theme) = (lines, *theme);
        let row = LayoutBuilder::new(move |_, constraints| {
            // Folded to icons there is only room for the picture.
            if constraints.max_width() < 80.0 {
                return Align::new(AlignmentDirectional::CENTER_START, media.clone()).into();
            }
            let mut parts: Vec<Widget> = vec![media.clone(), Expanded::new(title.clone()).into()];
            if menu {
                parts.push(icon(Glyph::ChevronDown, 16.0, theme.muted_foreground));
            }
            Row::new(parts).spacing(8.0).into()
        });
        let fill = if menu && (state.hovered || state.pressed) {
            mix(fill(&theme), theme.foreground, 7)
        } else {
            Color::TRANSPARENT
        };
        Container::new()
            .height(48.0)
            .padding(EdgeInsets::symmetric(0.0, 6.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(row)
            .into()
    }
}

impl From<SidebarTile> for Widget {
    fn from(value: SidebarTile) -> Self {
        let label = with(&value.title, value.subtitle.as_deref());
        if value.menu.is_empty() {
            return Builder::new(move |context| {
                let tile = value.draw(&Theme::of(context), Interaction::default());
                Semantics::new(ExcludeSemantics::new(tile))
                    .label(label.clone())
                    .into()
            })
            .into();
        }
        let rows: Vec<ListRow> = value.menu.iter().cloned().map(ListRow::from).collect();
        ListPopup::new(
            move |_| {
                let tile = value.clone();
                Pressable::new(label.clone(), move |theme, state| tile.draw(theme, state))
            },
            rows,
        )
        .into()
    }
}
```
