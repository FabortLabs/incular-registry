//! Navigation at the side of an app. It folds to icons or out of sight, and
//! covers the page in a narrow window.

use super::{
    button::{Button, ButtonVariant},
    marks::{Mark, mark},
    modal::Modal,
    motion::glide,
    sidebar_items::{INSET, SidebarSection, fill},
    theme::Theme,
};
use incular::{
    config::{Clip, StackFit},
    gestures::KeyEventResult,
    prelude::*,
    widgets::{HitTestBehavior, MouseRegion, OverflowBox},
};
use std::{cell::Cell, rc::Rc, time::Duration};

/// The width of a sidebar that shows only icons.
const ICONS: f32 = 48.0;

/// Whether a sidebar is open. Create it outside the build closure, and give
/// clones of it to the [`SidebarLayout`] and to whatever opens and closes it.
#[derive(Clone)]
pub struct SidebarState {
    open: Signal<bool>,
    /// Whether it covers the page of a narrow window.
    over: Signal<bool>,
    narrow: Rc<Cell<bool>>,
}

impl SidebarState {
    /// In a narrow window it is closed at first, whatever `open` is.
    #[must_use]
    pub fn new(open: bool) -> Self {
        Self {
            open: Signal::new(open),
            over: Signal::new(false),
            narrow: Rc::default(),
        }
    }

    /// Whether the sidebar is open beside the page, for the app to remember.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    pub fn toggle(&self) {
        let signal = if self.narrow.get() {
            &self.over
        } else {
            &self.open
        };
        signal.set(!signal.get_untracked());
    }

    /// Closes the one that covers the page, after someone went elsewhere.
    pub fn close_over(&self) {
        self.over.set(false);
    }
}

/// The button that opens and closes the sidebar, for the top of the page.
#[must_use]
pub fn sidebar_trigger(state: &SidebarState) -> Button {
    let state = state.clone();
    Button::icon("Toggle the sidebar", |color| mark(Mark::Panel, 16.0, color))
        .variant(ButtonVariant::Ghost)
        .on_press(move || state.toggle())
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SidebarSide {
    /// The left, or the right in right-to-left text.
    #[default]
    Start,
    End,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SidebarVariant {
    /// Against the edge, with a line beside the page.
    #[default]
    Flush,
    /// A card of its own.
    Floating,
    /// The page is the card, on the background of the sidebar.
    Inset,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SidebarCollapse {
    /// Slides out of sight.
    #[default]
    Hide,
    /// Keeps the icons.
    Icons,
    Never,
}

#[derive(Clone)]
pub struct Sidebar {
    label: String,
    header: Option<Widget>,
    sections: Vec<SidebarSection>,
    bottom: Vec<SidebarSection>,
    footer: Option<Widget>,
    side: SidebarSide,
    variant: SidebarVariant,
    collapse: SidebarCollapse,
    width: f32,
}

impl Sidebar {
    /// `label` names the navigation for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        sections: impl IntoIterator<Item = SidebarSection>,
    ) -> Self {
        Self {
            label: label.into(),
            header: None,
            sections: sections.into_iter().collect(),
            bottom: Vec::new(),
            footer: None,
            side: SidebarSide::default(),
            variant: SidebarVariant::default(),
            collapse: SidebarCollapse::default(),
            width: 256.0,
        }
    }

    /// Stays at the top while the sections scroll, such as a [`super::sidebar_items::SidebarTile`].
    #[must_use]
    pub fn header(mut self, header: impl Into<Widget>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// A section that stays under the ones that scroll, for help and settings.
    #[must_use]
    pub fn bottom(mut self, section: SidebarSection) -> Self {
        self.bottom.push(section);
        self
    }

    /// Stays at the bottom.
    #[must_use]
    pub fn footer(mut self, footer: impl Into<Widget>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    #[must_use]
    pub fn side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }

    #[must_use]
    pub fn variant(mut self, variant: SidebarVariant) -> Self {
        self.variant = variant;
        self
    }

    /// What closing it leaves.
    #[must_use]
    pub fn collapse(mut self, collapse: SidebarCollapse) -> Self {
        self.collapse = collapse;
        self
    }

    /// The width while it is open. Defaults to 256.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The header, sections and footer.
    fn content(&self, theme: &Theme, folded: bool) -> Widget {
        let sections = self
            .sections
            .iter()
            .map(|section| section.build(theme, folded));
        let sections = Column::new(sections)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let fixed = |part: Widget| Padding::new(EdgeInsets::all(INSET), part).into();
        let mut parts: Vec<Widget> = Vec::new();
        parts.extend(self.header.clone().map(fixed));
        parts.push(Expanded::new(SingleChildScrollView::new(sections)).into());
        let bottom = self.bottom.iter();
        parts.extend(bottom.map(|section| section.build(theme, folded)));
        parts.extend(self.footer.clone().map(fixed));
        let column = Column::new(parts).cross_axis_alignment(CrossAxisAlignment::Stretch);
        Semantics::new(column)
            .role(SemanticRole::Navigation)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    /// The panel beside the page, which takes `width` of the room.
    fn beside(&self, theme: &Theme, open: bool, width: f32) -> Widget {
        let folded = !open && self.collapse == SidebarCollapse::Icons;
        let line = BorderSide::new(theme.border, 1.0, BorderStyle::Solid);
        let decoration = match (self.variant, self.side) {
            (SidebarVariant::Flush, SidebarSide::Start) => BoxDecoration::new().directional_border(
                BorderDirectional::only(BorderSide::NONE, BorderSide::NONE, line, BorderSide::NONE),
            ),
            (SidebarVariant::Flush, SidebarSide::End) => BoxDecoration::new().directional_border(
                BorderDirectional::only(BorderSide::NONE, line, BorderSide::NONE, BorderSide::NONE),
            ),
            (SidebarVariant::Floating, _) => BoxDecoration::new()
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(theme.radius)),
            (SidebarVariant::Inset, _) => BoxDecoration::new(),
        };
        let panel = Container::new()
            .decoration(decoration.color(fill(theme)))
            .child(self.content(theme, folded));
        let around = if self.variant == SidebarVariant::Floating {
            INSET
        } else {
            0.0
        };
        let panel = Padding::new(EdgeInsets::all(around), panel);
        // Sliding out of sight it keeps its width; folding, it does not.
        let laid_out = if self.collapse == SidebarCollapse::Icons {
            width
        } else {
            self.width
        };
        let edge = match self.side {
            SidebarSide::Start => AlignmentDirectional::CENTER_END,
            SidebarSide::End => AlignmentDirectional::CENTER_START,
        };
        let panel = OverflowBox::new(panel)
            .alignment(edge)
            .min_width(laid_out)
            .max_width(laid_out);
        SizedBox::new()
            .width(width)
            .child(ClipRect::new(panel))
            .into()
    }

    /// The width it takes.
    const fn taken(&self, open: bool) -> f32 {
        match (open, self.collapse) {
            (true, _) | (false, SidebarCollapse::Never) => self.width,
            (false, SidebarCollapse::Hide) => 0.0,
            (false, SidebarCollapse::Icons) => match self.variant {
                SidebarVariant::Floating => 2.0_f32.mul_add(INSET, ICONS + 2.0),
                SidebarVariant::Flush | SidebarVariant::Inset => ICONS + 1.0,
            },
        }
    }
}

/// A page with its sidebar. It fills its parent, and is 600 high in one that
/// scrolls.
///
/// Control and B, or Command and B, open and close the sidebar while the
/// focus is in here.
#[derive(Clone)]
pub struct SidebarLayout {
    state: SidebarState,
    sidebar: Rc<dyn Fn() -> Sidebar>,
    page: Widget,
    narrow: f32,
}

impl SidebarLayout {
    /// `sidebar` runs again when a signal that it reads changes.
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
            narrow: 640.0,
        }
    }

    /// The width below which the sidebar covers the page. Defaults to 640.
    #[must_use]
    pub fn narrow_below(mut self, width: f32) -> Self {
        self.narrow = width;
        self
    }

    fn beside(&self, theme: Theme) -> Widget {
        let layout = self.clone();
        let panel = Builder::new(move |_| {
            let sidebar = (layout.sidebar)();
            let open = layout.state.open.get();
            let taken = sidebar.taken(open);
            glide(taken, taken, Duration::from_millis(200), move |width| {
                if width < 1.0 {
                    return SizedBox::shrink().into();
                }
                sidebar.beside(&theme, open, width)
            })
        });
        let sidebar = (self.sidebar)();
        let inset = sidebar.variant == SidebarVariant::Inset;
        let page: Widget = if inset {
            Container::new()
                .margin(EdgeInsets::all(INSET))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.background)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius + 4.0)),
                )
                .child(self.page.clone())
                .into()
        } else {
            self.page.clone()
        };
        let page = Expanded::new(Stack::new([page]).fit(StackFit::Expand)).into();
        let rail = self.rail(&theme, &sidebar);
        let mut parts: Vec<Widget> = vec![panel.into()];
        parts.extend(rail);
        parts.push(page);
        if sidebar.side == SidebarSide::End {
            parts.reverse();
        }
        let row = Row::new(parts).cross_axis_alignment(CrossAxisAlignment::Stretch);
        let behind = if inset {
            fill(&theme)
        } else {
            theme.background
        };
        Container::new().color(behind).child(row).into()
    }

    /// The edge of the sidebar, which a click opens and closes.
    fn rail(&self, theme: &Theme, sidebar: &Sidebar) -> Option<Widget> {
        const WIDTH: f32 = 8.0;
        if sidebar.collapse == SidebarCollapse::Never {
            return None;
        }
        let (state, line) = (self.state.clone(), theme.input);
        let rail = Widget::with_mounted_value(
            || Signal::new(false),
            move |hovered, _| {
                let color = if hovered.get() {
                    line
                } else {
                    Color::TRANSPARENT
                };
                let line = Container::new().width(2.0).color(color);
                let state = state.clone();
                let area = GestureDetector::new(Center::new(line))
                    .behavior(HitTestBehavior::Opaque)
                    // The trigger does the same for everyone.
                    .exclude_from_semantics(true)
                    .on_tap(move || state.toggle());
                let (enter, leave) = (hovered.clone(), hovered.clone());
                MouseRegion::new(area)
                    .cursor(MouseCursor::ResizeHorizontal)
                    .on_enter(move |_| {
                        enter.set(true);
                    })
                    .on_exit(move |_| {
                        leave.set(false);
                    })
                    .into()
            },
        );
        // Over the page, so as to take no room.
        let over = PositionedDirectional::new(rail)
            .top(0.0)
            .bottom(0.0)
            .width(WIDTH);
        let over = match sidebar.side {
            SidebarSide::Start => over.start(0.0),
            SidebarSide::End => over.end(0.0),
        };
        let strip = Stack::new([over]).clip_behavior(Clip::None);
        Some(SizedBox::new().width(0.0).child(strip).into())
    }

    fn over(&self, theme: Theme) -> Widget {
        let sidebar = (self.sidebar)();
        let label = sidebar.label.clone();
        let alignment = match sidebar.side {
            SidebarSide::Start => Alignment::CENTER_LEFT,
            SidebarSide::End => Alignment::CENTER_RIGHT,
        };
        let build = self.sidebar.clone();
        let modal = Modal::new(label, self.state.over.clone(), move |_, window| {
            let build = build.clone();
            Builder::new(move |_| {
                let sidebar = build();
                Container::new()
                    .width(288.0_f32.min(window.width - 48.0))
                    .height(window.height)
                    .color(fill(&theme))
                    .child(sidebar.content(&theme, false))
                    .into()
            })
            .into()
        })
        .alignment(alignment);
        Stack::new([self.page.clone(), modal.into()])
            .fit(StackFit::Expand)
            .into()
    }
}

impl From<SidebarLayout> for Widget {
    fn from(value: SidebarLayout) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let (layout, state) = (value.clone(), value.state.clone());
            let page = LayoutBuilder::new(move |_, constraints| {
                let narrow = constraints.max_width() < layout.narrow;
                layout.state.narrow.set(narrow);
                if narrow {
                    layout.over(theme)
                } else {
                    layout.beside(theme)
                }
            });
            // In a page that scrolls there is no height to fill.
            let page = LimitedBox::new(page).max_height(600.0);
            Focus::new(page)
                .can_request_focus(false)
                .skip_traversal(true)
                .include_semantics(false)
                .on_key_event(move |_, event| {
                    let shortcut = Modifiers::CONTROL | Modifiers::META;
                    let pressed = event.state.is_down() && !event.repeat;
                    if pressed && event.code == Code::KeyB && event.modifiers.intersects(shortcut) {
                        state.toggle();
                        KeyEventResult::Handled
                    } else {
                        KeyEventResult::Ignored
                    }
                })
                .into()
        })
        .into()
    }
}
