use crate::ui::flow_chart::{FlowArrow, FlowChart, FlowShape, FlowStep};
use incular::prelude::*;

pub fn preview() -> Widget {
    FlowChart::new(
        "How an order is sent",
        [
            FlowStep::new("Order comes in", 1.0, 0.0).shape(FlowShape::End),
            FlowStep::new("In stock?", 1.0, 1.0).shape(FlowShape::Choice),
            FlowStep::new("Order more", 0.0, 2.0),
            FlowStep::new("Pack it", 1.0, 2.0),
            FlowStep::new("Tell the customer", 0.0, 3.0),
            FlowStep::new("Send it", 1.0, 3.0).shape(FlowShape::End),
        ],
        [
            FlowArrow::new(0, 1),
            FlowArrow::new(1, 2).label("No"),
            FlowArrow::new(1, 3).label("Yes"),
            FlowArrow::new(2, 4),
            FlowArrow::new(3, 5),
        ],
    )
    .into()
}
