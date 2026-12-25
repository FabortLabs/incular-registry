use crate::ui::{
    avatar::Avatar,
    blocks::{
        app_shell::AppShell,
        inbox::{Inbox, Mail},
    },
    breadcrumb::Breadcrumb,
    icons::lucide,
    sidebar::{Sidebar, SidebarCollapse, SidebarState},
    sidebar_items::{SidebarItem, SidebarSection, SidebarTile},
    theme::Theme,
    vector::vector,
};
use incular::prelude::*;

/// Who wrote, about what, when, and what.
const MAILS: [[&str; 4]; 6] = [
    [
        "Grace Hopper",
        "The meeting tomorrow",
        "9:34",
        "We meet at ten in the small room. Bring what you have of the plan, even if it is not finished.",
    ],
    [
        "Alan Turing",
        "Re: The new layout",
        "8:12",
        "I like the second one. The first is prettier, but I could not find the search.",
    ],
    [
        "Katherine Johnson",
        "The numbers for May",
        "Yesterday",
        "They are in the shared folder. Two of them surprised me, so I counted twice.",
    ],
    [
        "Edsger Dijkstra",
        "A shorter way",
        "Yesterday",
        "There is a path that avoids both bridges. I drew it on the back of the map.",
    ],
    [
        "Barbara Liskov",
        "Lunch on Friday?",
        "Monday",
        "The place at the corner is open again. I would book a table for four.",
    ],
    [
        "Donald Knuth",
        "A mistake on page 112",
        "Monday",
        "It is only a comma, but it changes what the sentence says.",
    ],
];

fn message(index: usize) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let [from, subject, date, text] = MAILS[index % MAILS.len()];
        let who = Column::new([
            Text::new(from).style(Theme::label(theme.foreground)),
            Text::new(date).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let who = Row::new([Avatar::new(from).into(), Widget::from(who)]).spacing(12.0);
        Column::new([
            Text::new(subject)
                .style(Theme::title(theme.foreground))
                .into(),
            Widget::from(who),
            Text::new(text).style(Theme::text(theme.foreground)).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(20.0)
        .into()
    })
    .into()
}

pub fn preview() -> Widget {
    let mails = MAILS.iter().enumerate();
    let mails = mails.map(|(index, [from, subject, date, start])| Mail {
        from: (*from).into(),
        subject: (*subject).into(),
        date: (*date).into(),
        start: (*start).into(),
        unread: index < 2,
    });
    let inbox = Inbox::new("Inbox", mails, Signal::new(Some(0)), message);
    let sidebar = || {
        let folder = |label: &str, icon| {
            SidebarItem::new(label).icon(move |color| vector(icon, 16.0, color))
        };
        let folders = [
            folder("Inbox", lucide::INBOX).active(true).badge("2"),
            folder("Drafts", lucide::FILE),
            folder("Sent", lucide::SEND),
            folder("Archive", lucide::ARCHIVE),
            folder("Bin", lucide::TRASH),
        ];
        Sidebar::new("Folders", [SidebarSection::new(folders)])
            .collapse(SidebarCollapse::Icons)
            .footer(
                SidebarTile::new("Ada Lovelace", Avatar::new("Ada Lovelace").size(32.0))
                    .subtitle("ada@example.com"),
            )
    };
    AppShell::new(SidebarState::new(false), sidebar, inbox)
        .trail(Breadcrumb::new("Path", "Inbox").link("Mail", || {}))
        .fills()
        .into()
}
