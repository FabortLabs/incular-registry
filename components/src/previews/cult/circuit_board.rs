use crate::ui::{
    cult::circuit_board::{CircuitBoard, CircuitNode},
    icons::lucide,
    theme::Theme,
    vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let node = |name, x, y, icon| {
        let look = Builder::new(move |context| vector(icon, 20.0, Theme::of(context).foreground));
        CircuitNode::new(name, Offset::new(x, y), look)
    };
    let nodes = [
        node("People", 0.08, 0.15, lucide::USERS),
        node("Files", 0.08, 0.5, lucide::FILE),
        node("Clock", 0.08, 0.85, lucide::CLOCK),
        node("Server", 0.5, 0.5, lucide::BOT),
        node("Letters", 0.92, 0.25, lucide::SEND),
        node("Archive", 0.92, 0.75, lucide::ARCHIVE),
    ];
    let lines = [[0, 3], [1, 3], [2, 3], [3, 4], [3, 5]];
    CircuitBoard::new("How a request travels", nodes, lines).into()
}
