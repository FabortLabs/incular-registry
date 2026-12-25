use crate::ui::kokonutui::cart_button::CartButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    example(0)
}

/// In the cart
pub fn in_the_cart() -> Widget {
    example(2)
}

fn example(quantity: u32) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(quantity),
        |quantity, _| {
            CartButton::new("Lemon tart", quantity.clone())
                .most(6)
                .into()
        },
    )
}
