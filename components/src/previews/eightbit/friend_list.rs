use crate::ui::eightbit::friend_list::{Friend, FriendList, Presence};
use incular::prelude::*;

pub fn preview() -> Widget {
    FriendList::new(
        "Friends",
        [
            Friend::new("pixelpaula", "In the lobby", Presence::Online),
            Friend::new("grog", "Castle, floor 3", Presence::Playing),
            Friend::new("moth_lamp", "In the lobby", Presence::Online),
            Friend::new("oldtimer", "Seen 4 days ago", Presence::Offline),
        ],
        |_| {},
    )
    .into()
}
