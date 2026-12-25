use crate::ui::reui::cascader::{Cascader, Node};
use incular::prelude::*;

pub fn preview() -> Widget {
    let nodes = [
        Node::new("Clothing").children([
            Node::new("Shirts").children([Node::new("Linen"), Node::new("Flannel")]),
            Node::new("Shoes").children([Node::new("Boots"), Node::new("Trainers")]),
            Node::new("Hats"),
        ]),
        Node::new("Kitchen").children([Node::new("Pans"), Node::new("Knives")]),
        Node::new("Garden").children([Node::new("Pots"), Node::new("Seeds")]),
        Node::new("Gift cards"),
    ];
    Cascader::new("Category", nodes, Signal::new(None)).into()
}
