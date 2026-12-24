use crate::ui::elevenlabs::bar_visualizer::{AgentState, BarVisualizer};
use incular::prelude::*;

pub fn preview() -> Widget {
    let levels = [0.2, 0.45, 0.7, 0.4, 0.9, 1.0, 0.65, 0.8, 0.5, 0.3, 0.15];
    let speaking = BarVisualizer::new(AgentState::Speaking, Signal::new(levels.to_vec()));
    let thinking = BarVisualizer::new(AgentState::Thinking, Signal::new(Vec::new()));
    Column::new([speaking, thinking].map(|bars| {
        SizedBox::new().width(260.0).height(80.0).child(bars)
    }))
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
