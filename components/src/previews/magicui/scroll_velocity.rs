use crate::ui::{magicui::scroll_velocity::ScrollVelocity, scroll_area::ScrollArea};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(ScrollController::new, |scroll, _| {
        let bands = ScrollVelocity::new(scroll.clone(), ["Scroll the page", "Faster and faster"]);
        let page = SizedBox::new().height(1200.0).child(Align::new(
            Alignment::TOP_CENTER,
            Padding::new(EdgeInsets::symmetric(0.0, 90.0), bands),
        ));
        SizedBox::new()
            .height(300.0)
            .child(ScrollArea::new(page).controller(scroll.clone()))
            .into()
    })
}
