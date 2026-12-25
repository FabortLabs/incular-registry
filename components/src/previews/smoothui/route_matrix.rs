use crate::ui::smoothui::route_matrix::{RouteMatrix, Strategy};
use incular::prelude::*;

pub fn preview() -> Widget {
    let strategy = |name: &str, cost: &str, shares: [u8; 3]| Strategy {
        name: name.into(),
        cost: cost.into(),
        shares: shares.to_vec(),
    };
    let strategies = [
        strategy("Cheap", "$0.004", [82, 18, 0]),
        strategy("Balanced", "$0.021", [45, 40, 15]),
        strategy("Best", "$0.094", [0, 25, 75]),
    ];
    let places = ["Small", "Medium", "Large"];
    let matrix = RouteMatrix::new("Which model", places, strategies, Signal::new(1));
    SizedBox::new().width(400.0).child(matrix).into()
}
