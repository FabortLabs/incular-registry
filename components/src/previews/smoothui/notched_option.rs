use crate::ui::smoothui::notched_option::NotchedOption;
use incular::prelude::*;

pub fn preview() -> Widget {
    let options = [
        (
            "Dry storage",
            "Under a roof from October to April.",
            "$90",
            true,
        ),
        (
            "New paint",
            "Two coats below the water line.",
            "$240",
            false,
        ),
    ];
    let options = options.map(|(name, about, price, on)| {
        let option = NotchedOption::new(name, about, Signal::new(on)).price(price);
        SizedBox::new().width(280.0).child(option)
    });
    Wrap::new(options).spacing(16.0).run_spacing(16.0).into()
}
