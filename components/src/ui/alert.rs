//! A message that stays in the page: a note, warning or error.

use super::theme::Theme;
use incular::prelude::*;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AlertVariant {
    #[default]
    Note,
    Destructive,
}

#[derive(Clone, Debug)]
pub struct Alert {
    title: String,
    description: Option<String>,
    variant: AlertVariant,
}

impl Alert {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            variant: AlertVariant::default(),
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        // The title and border carry the variant; the description stays in
        // the readable muted colour on either theme.
        let (title, border, role) = match self.variant {
            AlertVariant::Note => (theme.card_foreground, theme.border, SemanticRole::Status),
            AlertVariant::Destructive => (
                theme.card_foreground,
                theme.destructive,
                SemanticRole::Alert,
            ),
        };
        let mut lines: Vec<Widget> = vec![
            Text::new(self.title.clone())
                .style(Theme::label(title))
                .into(),
        ];
        lines.extend(self.description.clone().map(|description| {
            Text::new(description)
                .style(Theme::text(theme.muted_foreground))
                .into()
        }));
        Semantics::new(
            Container::new()
                .padding(EdgeInsets::symmetric(16.0, 12.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.card)
                        .border(Border::new(1.0, border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(
                    Column::new(lines)
                        .main_axis_size(MainAxisSize::Min)
                        .cross_axis_alignment(CrossAxisAlignment::Start)
                        .spacing(2.0),
                ),
        )
        .role(role)
        .live_region(true)
        .into()
    }
}

impl From<Alert> for Widget {
    fn from(value: Alert) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
