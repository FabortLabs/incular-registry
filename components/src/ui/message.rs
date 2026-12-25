//! A message in a conversation: who sent it, what it says and when.

use super::{bubble::BubbleSide, theme::Theme};
use incular::prelude::*;

/// Lines up small text with the words in a bubble.
const INDENT: f32 = 12.0;

/// The content under a name and over a footnote, beside a picture.
#[derive(Clone)]
pub struct Message {
    content: Vec<Widget>,
    side: BubbleSide,
    avatar: Option<Widget>,
    header: Option<String>,
    footer: Option<Widget>,
}

impl Message {
    /// `content` is usually one [`super::bubble::Bubble`], or several with
    /// attachments between them. Give each the same side as the message.
    #[must_use]
    pub fn new(content: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        Self {
            content: content.into_iter().map(Into::into).collect(),
            side: BubbleSide::default(),
            avatar: None,
            header: None,
            footer: None,
        }
    }

    #[must_use]
    pub fn side(mut self, side: BubbleSide) -> Self {
        self.side = side;
        self
    }

    /// A picture of the sender, 32 high.
    #[must_use]
    pub fn avatar(mut self, avatar: impl Into<Widget>) -> Self {
        self.avatar = Some(avatar.into());
        self
    }

    /// A line above the content, usually the sender's name.
    #[must_use]
    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// A line below the content, such as the time.
    #[must_use]
    pub fn footer(mut self, footer: impl Into<String>) -> Self {
        let footer = footer.into();
        self.footer = Some(
            Builder::new(move |context| {
                let theme = Theme::of(context);
                let footer = Text::new(footer.clone()).style(Theme::small(theme.muted_foreground));
                Padding::new(EdgeInsets::symmetric(INDENT, 0.0), footer).into()
            })
            .into(),
        );
        self
    }

    /// Something else below the content, such as buttons to copy it or to try
    /// again.
    #[must_use]
    pub fn actions(mut self, actions: impl Into<Widget>) -> Self {
        self.footer = Some(actions.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let edge = match self.side {
            BubbleSide::Start => AlignmentDirectional::CENTER_START,
            BubbleSide::End => AlignmentDirectional::CENTER_END,
        };
        let aligned = |line: Widget| Align::new(edge, line).height_factor(1.0);
        let mut lines: Vec<Widget> = Vec::new();
        lines.extend(self.header.clone().map(|header| {
            let style = Theme::small(theme.muted_foreground).font_weight(FontWeight::MEDIUM);
            let header = Text::new(header).style(style);
            aligned(Padding::new(EdgeInsets::symmetric(INDENT, 0.0), header).into()).into()
        }));
        lines.extend(self.content.iter().cloned());
        let body = stretched(lines);
        let mut parts: Vec<Widget> = self.avatar.clone().into_iter().collect();
        parts.push(Expanded::new(body).into());
        if self.side == BubbleSide::End {
            parts.reverse();
        }
        let row = Row::new(parts)
            .cross_axis_alignment(CrossAxisAlignment::End)
            .spacing(8.0);
        let Some(footer) = self.footer.clone() else {
            return row.into();
        };
        // The picture stays beside the content, so the footer is on its own.
        let room = if self.avatar.is_some() { 40.0 } else { 0.0 };
        let insets = match self.side {
            BubbleSide::Start => EdgeInsetsDirectional::only(room, 0.0, 0.0, 0.0),
            BubbleSide::End => EdgeInsetsDirectional::only(0.0, 0.0, room, 0.0),
        };
        stretched(vec![
            row.into(),
            Padding::new(insets, aligned(footer)).into(),
        ])
    }
}

fn stretched(lines: Vec<Widget>) -> Widget {
    Column::new(lines)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(6.0)
        .into()
}

impl From<Message> for Widget {
    fn from(value: Message) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
