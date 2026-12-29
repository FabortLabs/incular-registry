# Option list

Options filtered by a search text and highlighted by key: what autocompletes, comboboxes and command palettes share.

```sh
cargo incular add option_list
```

- Works with incular 0.1.6
- Also adds: icon, roving, theme

## ui/option_list.rs

```rust
//! Options filtered by a search text and highlighted by key: what
//! autocompletes, comboboxes and command palettes share.
//!
//! Focus stays in the search field. Up and Down move the highlight and
//! Enter chooses.

use super::{
    icon::{Glyph, icon},
    roving::{Direction, step},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior, MouseRegion},
};
use std::rc::Rc;

const ROW: f32 = 32.0;
const HEADING: f32 = 28.0;
const PADDING: f32 = 4.0;

/// Something to choose in an [`OptionList`].
#[derive(Clone)]
pub struct ListOption {
    pub label: String,
    /// The heading it is under.
    pub group: Option<String>,
    /// Drawn at the end of the row, such as a keyboard shortcut.
    pub hint: Option<String>,
    pub enabled: bool,
    /// Whether it is the current choice, which has a check mark.
    pub chosen: bool,
    pub on_choose: Rc<dyn Fn()>,
}

impl ListOption {
    #[must_use]
    pub fn new(label: impl Into<String>, on_choose: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            group: None,
            hint: None,
            enabled: true,
            chosen: false,
            on_choose: Rc::new(on_choose),
        }
    }
}

/// Whether every word of `query` is somewhere in `label`, in any case.
#[must_use]
pub fn matches(label: &str, query: &str) -> bool {
    let label = label.to_lowercase();
    query
        .to_lowercase()
        .split_whitespace()
        .all(|word| label.contains(word))
}

/// The highlight and scroll position of a list. Clones share them.
#[derive(Clone)]
pub struct OptionListState {
    highlighted: Signal<Option<usize>>,
    scroll: ScrollController,
}

impl Default for OptionListState {
    fn default() -> Self {
        Self {
            highlighted: Signal::new(None),
            scroll: ScrollController::new(),
        }
    }
}

impl OptionListState {
    /// Starts with the first row highlighted, ready for Enter.
    #[must_use]
    pub fn at_first() -> Self {
        Self {
            highlighted: Signal::new(Some(0)),
            ..Self::default()
        }
    }

    /// Highlights nothing, or the row `row` of the list.
    pub fn highlight(&self, row: Option<usize>) {
        self.highlighted.set(row);
    }
}

/// The options that match a search, in order.
#[derive(Clone)]
pub struct OptionList {
    options: Rc<[ListOption]>,
    state: OptionListState,
    empty: String,
    height: f32,
}

impl OptionList {
    #[must_use]
    pub fn new(
        options: impl IntoIterator<Item = ListOption>,
        query: &str,
        state: OptionListState,
    ) -> Self {
        Self {
            options: options
                .into_iter()
                .filter(|option| matches(&option.label, query))
                .collect(),
            state,
            empty: "No results".into(),
            height: 240.0,
        }
    }

    /// Shown when nothing matches.
    #[must_use]
    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = empty.into();
        self
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.options.is_empty()
    }

    /// The first row that can be chosen.
    #[must_use]
    pub fn first(&self) -> Option<usize> {
        self.options.iter().position(|option| option.enabled)
    }

    /// Like [`Self::on_key`], but Enter does nothing when nothing matches,
    /// instead of leaving the search field.
    #[must_use]
    pub fn on_search_key(&self, event: &KeyboardEvent) -> bool {
        self.on_key(event) || matches!(event.code, Code::Enter | Code::NumpadEnter)
    }

    /// Moves the highlight or chooses; returns whether it used the key.
    #[must_use]
    pub fn on_key(&self, event: &KeyboardEvent) -> bool {
        let current = self.state.highlighted.get_untracked();
        match event.code {
            Code::ArrowDown | Code::ArrowUp => {
                let enabled: Vec<bool> = self.options.iter().map(|option| option.enabled).collect();
                let vertical = Direction::Vertical;
                let next = step(event.code, current, &enabled, vertical, TextDirection::Ltr);
                if let Some(next) = next {
                    self.state.highlighted.set(Some(next));
                    self.reveal(next);
                }
                true
            }
            Code::Enter | Code::NumpadEnter => {
                let option = current.and_then(|current| self.options.get(current));
                let option = option.filter(|option| option.enabled);
                if let Some(option) = option.filter(|_| !event.repeat) {
                    (option.on_choose)();
                }
                option.is_some()
            }
            _ => false,
        }
    }

    /// The heading above `row`, if a group starts there.
    fn heading(&self, row: usize) -> Option<&String> {
        let group = self.options[row].group.as_ref();
        let before = row
            .checked_sub(1)
            .map(|row| self.options[row].group.as_ref());
        group.filter(|_| before != Some(group))
    }

    /// Where `row` starts in the scrolled content, its heading included.
    fn top(&self, row: usize) -> f32 {
        (0..row).fold(PADDING, |top, row| {
            top + ROW + self.heading(row).map_or(0.0, |_| HEADING)
        })
    }

    fn reveal(&self, row: usize) {
        let scroll = &self.state.scroll;
        if !scroll.has_clients() {
            return;
        }
        let top = self.top(row) - PADDING;
        let bottom = self.top(row + 1) + PADDING - scroll.viewport_extent();
        let target = scroll.offset().max(bottom).min(top);
        scroll.jump_to(target.clamp(scroll.min_offset(), scroll.max_offset()));
    }

    /// Draws the list, named `label` for assistive technology.
    #[must_use]
    pub fn view(&self, label: &str, theme: &Theme) -> Widget {
        if self.is_empty() {
            let text = Text::new(self.empty.clone()).style(Theme::text(theme.muted_foreground));
            return Semantics::new(Padding::new(EdgeInsets::all(12.0), text))
                .live_region(true)
                .into();
        }
        let highlighted = self.state.highlighted.get();
        let mut rows: Vec<Widget> = Vec::new();
        for (index, option) in self.options.iter().enumerate() {
            rows.extend(self.heading(index).map(|heading| {
                Container::new()
                    .height(HEADING)
                    .padding(EdgeInsets::symmetric(8.0, 6.0))
                    .child(Text::new(heading.clone()).style(Theme::small(theme.muted_foreground)))
                    .into()
            }));
            rows.push(self.row(theme, index, option, highlighted == Some(index)));
        }
        let column = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let height = (self.top(self.options.len()) + PADDING).min(self.height);
        Semantics::new(
            Container::new()
                .constraints(Constraints::new(0.0, f32::INFINITY, 0.0, height))
                .child(
                    SingleChildScrollView::new(column)
                        .controller(self.state.scroll.clone())
                        .padding(EdgeInsets::all(PADDING)),
                ),
        )
        .role(SemanticRole::List)
        .label(label)
        .container(true)
        .explicit_child_nodes(true)
        .into()
    }

    fn row(&self, theme: &Theme, index: usize, option: &ListOption, highlighted: bool) -> Widget {
        let (fill, color) = if highlighted {
            (theme.accent, theme.accent_foreground)
        } else {
            (Color::TRANSPARENT, theme.popover_foreground)
        };
        let mut children: Vec<Widget> = vec![
            Expanded::new(
                Text::new(option.label.clone())
                    .style(Theme::text(color))
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis),
            )
            .into(),
        ];
        children.extend(option.hint.clone().map(|hint| {
            Text::new(hint)
                .style(Theme::small(theme.muted_foreground))
                .into()
        }));
        if option.chosen {
            children.push(icon(Glyph::Check, 16.0, color));
        }
        let row = Container::new()
            .height(ROW)
            .padding(EdgeInsets::symmetric(8.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(theme.radius - PADDING)),
            )
            .child(Row::new(children).spacing(8.0));
        let mut content: Widget = ExcludeSemantics::new(row).into();
        if option.enabled {
            let (hover, choose) = (self.state.highlighted.clone(), option.on_choose.clone());
            content = MouseRegion::new(
                GestureDetector::new(content)
                    .behavior(HitTestBehavior::Opaque)
                    .exclude_from_semantics(true)
                    .on_tap(move || choose()),
            )
            .cursor(MouseCursor::Click)
            .on_enter(move |_| {
                hover.set(Some(index));
            })
            .into();
        } else {
            content = Opacity::new(0.5, content).into();
        }
        let mut semantics = Semantics::new(content)
            .role(SemanticRole::ListItem)
            .label(option.label.clone())
            .selected(highlighted)
            .enabled(option.enabled)
            .container(true);
        if option.enabled {
            let choose = option.on_choose.clone();
            semantics = semantics.on_tap(move || choose());
        }
        semantics.into()
    }
}
```
