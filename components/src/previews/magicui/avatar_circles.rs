use crate::ui::magicui::avatar_circles::AvatarCircles;
use incular::prelude::*;

pub fn preview() -> Widget {
    AvatarCircles::new()
        .person("Ada Lovelace")
        .person("Grace Hopper")
        .person("Alan Turing")
        .person("Edsger Dijkstra")
        .more(99)
        .into()
}
