use crate::ui::{
    assistantui::conversation_map::{ConversationMap, Turn},
    theme::Theme,
};
use incular::prelude::*;

const TURNS: [(&str, &str); 6] = [
    ("You", "When is high water?"),
    (
        "Guide",
        "At 14:20 today, and at 14:58 tomorrow. It is a spring tide, so the \
         water rises more than usual, and the lower path is closed.",
    ),
    ("You", "Can I still walk to the island?"),
    (
        "Guide",
        "Yes, until about noon. Start back by eleven, and you have an hour to spare.",
    ),
    ("You", "What should I bring?"),
    ("Guide", "Boots, water, and a light."),
];

pub fn preview() -> Widget {
    let now = Signal::new(1);
    let turns = TURNS.map(|(who, text)| Turn::new(who, text));
    let map = ConversationMap::new(turns, now.clone(), |_| {});
    let page = Builder::new(move |context| {
        let theme = Theme::of(context);
        let (who, text) = TURNS.get(now.get()).copied().unwrap_or(TURNS[0]);
        let words = [
            Text::new(who).style(Theme::label(theme.foreground)),
            Text::new(text).style(Theme::text(theme.muted_foreground)),
        ];
        Column::new(words)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(6.0)
            .into()
    });
    Row::new([Expanded::new(page).into(), Widget::from(map)])
        .spacing(24.0)
        .into()
}
