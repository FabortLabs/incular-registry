use crate::ui::file_tree::{FileTree, TreeNode};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(["src".into(), "src/pages".into()].into());
    let selected = Signal::new(Some("src/pages/home.rs".into()));
    let tree = FileTree::new(
        "Project files",
        [
            TreeNode::folder("assets", [TreeNode::file("logo.svg")]),
            TreeNode::folder(
                "src",
                [
                    TreeNode::folder(
                        "pages",
                        [TreeNode::file("home.rs"), TreeNode::file("settings.rs")],
                    ),
                    TreeNode::file("main.rs"),
                ],
            ),
            TreeNode::file("Cargo.toml"),
        ],
        open,
        selected,
    );
    Container::new().width(240.0).child(tree).into()
}
