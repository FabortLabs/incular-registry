use crate::ui::{
    diceui::query_builder::{Compare, Query, QueryBuilder},
    theme::Theme,
};
use incular::prelude::*;

const FIELDS: [&str; 4] = ["Name", "City", "Age", "Orders"];

fn sized(child: impl Into<Widget>) -> Widget {
    SizedBox::new().width(520.0).child(child).into()
}

/// The line below says the query in words.
pub fn preview() -> Widget {
    let start = Query::all([
        Query::rule(1, Compare::Is, "Paris"),
        Query::any([
            Query::rule(2, Compare::Above, "30"),
            Query::rule(3, Compare::Below, "5"),
        ]),
    ]);
    let query = Signal::new(start.clone());
    let changed = query.clone();
    let builder = QueryBuilder::new(FIELDS, start).on_change(move |now| {
        changed.set(now.clone());
    });
    let words = Builder::new(move |context| {
        let fields = FIELDS.map(str::to_owned);
        let words = query.get().words(&fields).to_string();
        let style = Theme::small(Theme::of(context).muted_foreground);
        Text::new(words).style(style).into()
    });
    sized(
        Column::new([Widget::from(builder), words.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0),
    )
}

/// Without groups
pub fn flat() -> Widget {
    let start = Query::any([Query::rule(0, Compare::Contains, "son")]);
    sized(QueryBuilder::new(FIELDS, start).depth(1))
}
