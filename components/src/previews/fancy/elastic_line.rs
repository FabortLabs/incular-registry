use crate::ui::fancy::elastic_line::ElasticLine;
use incular::prelude::*;

pub fn preview() -> Widget {
    SizedBox::new()
        .width(360.0)
        .child(ElasticLine::new())
        .into()
}
