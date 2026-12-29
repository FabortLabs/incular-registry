use crate::ui::assistantui::server_list::{Link, Server, ServerList};
use incular::prelude::*;

pub fn preview() -> Widget {
    const NONE: [&str; 0] = [];
    let files = ["read_file", "write_file", "list_folder"];
    let servers = [
        Server::new(
            "Files",
            "files-server --root ~/notes",
            Link::Connected,
            files,
        ),
        Server::new("Calendar", "calendar.example.com", Link::Locked, NONE),
        Server::new("Search", "search.example.com", Link::Connecting, NONE),
        Server::new("Printer", "print-server", Link::Failed, NONE),
    ];
    ServerList::new(servers, Signal::new(Some(0)), |_| {}).into()
}
