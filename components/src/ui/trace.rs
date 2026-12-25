//! The steps of a run, such as the tools an assistant called, each with what
//! came out of it.

use super::{
    icon::{Glyph, icon},
    letters::shimmer,
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TraceStatus {
    #[default]
    Done,
    /// It goes on now: a light passes over its title.
    Running,
    Failed,
    /// It has not started.
    Pending,
}

impl TraceStatus {
    const fn spoken(self) -> Option<&'static str> {
        match self {
            Self::Done => None,
            Self::Running => Some("running"),
            Self::Failed => Some("failed"),
            Self::Pending => Some("pending"),
        }
    }
}

type Icon = Rc<dyn Fn(Color) -> Widget>;

/// One line of a [`Trace`].
#[derive(Clone)]
pub struct TraceStep {
    title: String,
    detail: Option<String>,
    icon: Option<Icon>,
    status: TraceStatus,
    content: Option<Rc<dyn Fn() -> Widget>>,
    open: bool,
}

impl TraceStep {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            detail: None,
            icon: None,
            status: TraceStatus::default(),
            content: None,
            open: false,
        }
    }

    /// Fainter text after the title, such as how long it took.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// An icon before the title, 16 wide.
    #[must_use]
    pub fn icon(mut self, icon: impl Fn(Color) -> Widget + 'static) -> Self {
        self.icon = Some(Rc::new(icon));
        self
    }

    #[must_use]
    pub fn status(mut self, status: TraceStatus) -> Self {
        self.status = status;
        self
    }

    /// What the step shows when it is opened, even more steps.
    #[must_use]
    pub fn content(mut self, content: impl Fn() -> Widget + 'static) -> Self {
        self.content = Some(Rc::new(content));
        self
    }

    /// Whether it is open at first.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The line; `open` when there is something to open.
    fn line(&self, theme: &Theme, open: Option<bool>, state: Interaction) -> Widget {
        let color = match self.status {
            TraceStatus::Failed => theme.destructive_text(),
            _ if state.hovered => theme.foreground,
            _ => theme.muted_foreground,
        };
        let mut parts: Vec<Widget> = Vec::new();
        parts.extend(self.icon.as_ref().map(|icon| icon(color)));
        let title: Widget = if self.status == TraceStatus::Running {
            let style = Theme::text(theme.muted_foreground);
            shimmer(
                &self.title,
                &style,
                theme.foreground,
                Duration::from_secs(2),
            )
        } else {
            let title = Text::new(self.title.clone()).style(Theme::text(color));
            title.max_lines(Some(1)).into()
        };
        parts.push(Flexible::new(title).into());
        parts.extend(self.detail.clone().map(|detail| {
            Text::new(detail)
                .style(Theme::small(theme.muted_foreground))
                .max_lines(Some(1))
                .into()
        }));
        parts.extend(open.map(|open| {
            let glyph = if open {
                Glyph::ChevronDown
            } else {
                Glyph::ChevronRight
            };
            icon(glyph, 16.0, color)
        }));
        let row = Row::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        let row = Padding::new(EdgeInsets::symmetric(0.0, 2.0), row);
        let faint = self.status == TraceStatus::Pending;
        Opacity::new(if faint { 0.6 } else { 1.0 }, row).into()
    }

    fn spoken(&self) -> String {
        let status = self.status.spoken().map(str::to_owned);
        let parts = [Some(self.title.clone()), self.detail.clone(), status];
        parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
    }

    fn build(&self, opened: &Signal<bool>, theme: &Theme) -> Widget {
        let Some(content) = &self.content else {
            let line = self.line(theme, None, Interaction::default());
            return Semantics::new(ExcludeSemantics::new(line))
                .label(self.spoken())
                .into();
        };
        let open = opened.get();
        let (step, signal) = (self.clone(), opened.clone());
        let button = Pressable::new(self.spoken(), move |theme, state| {
            step.line(theme, Some(open), state)
        })
        .radius(4.0)
        .semantics(move |semantics| semantics.expanded(open))
        .on_press(move || {
            signal.set(!open);
        });
        let mut children: Vec<Widget> = vec![Row::new([Flexible::new(button)]).into()];
        if open {
            // Under the middle of the icon.
            let content = Container::new()
                .margin(EdgeInsetsDirectional::only(7.5, 4.0, 0.0, 4.0))
                .decoration(
                    BoxDecoration::new().directional_border(BorderDirectional::only(
                        BorderSide::NONE,
                        BorderSide::new(theme.border, 1.0, BorderStyle::Solid),
                        BorderSide::NONE,
                        BorderSide::NONE,
                    )),
                )
                .padding(EdgeInsetsDirectional::only(16.0, 0.0, 0.0, 0.0))
                .child(content());
            children.push(content.into());
        }
        Column::new(children)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }
}

impl From<TraceStep> for Widget {
    fn from(value: TraceStep) -> Self {
        let first = value.open;
        Self::with_mounted_value(
            move || Signal::new(first),
            move |opened, context| value.build(opened, &Theme::of(context)),
        )
    }
}

/// The steps, first to last.
#[derive(Clone)]
pub struct Trace {
    label: String,
    steps: Vec<TraceStep>,
}

impl Trace {
    /// `label` says what ran, for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, steps: impl IntoIterator<Item = TraceStep>) -> Self {
        Self {
            label: label.into(),
            steps: steps.into_iter().collect(),
        }
    }
}

impl From<Trace> for Widget {
    fn from(value: Trace) -> Self {
        let steps = Column::new(value.steps)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0);
        Semantics::new(steps)
            .role(SemanticRole::Group)
            .label(value.label)
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}
