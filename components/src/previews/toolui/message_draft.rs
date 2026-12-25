use crate::ui::toolui::message_draft::{DraftState, MessageDraft};
use incular::prelude::*;

pub fn preview() -> Widget {
    let draft = MessageDraft::new(
        ["Ada", "Grace"],
        "Meeting on Thursday",
        "Hello both,\n\nCould we move our meeting to three o'clock?",
        Signal::new(DraftState::Waiting),
    )
    .on_send(|| {});
    SizedBox::new().width(400.0).child(draft).into()
}
