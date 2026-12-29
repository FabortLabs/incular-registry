# File tree

Folders and files that open in place.

```sh
cargo incular add file_tree
```

- Works with incular 0.1.6
- Also adds: icon, pressable, theme

## Usage

```rust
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
```

## ui/file_tree.rs

```rust
//! Folders and files that open in place.

use super::{
    icon::{Glyph, icon},
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::{
    cell::RefCell,
    collections::{BTreeSet, HashMap},
    rc::Rc,
};

/// A file or folder of a [`FileTree`].
#[derive(Clone)]
pub struct TreeNode {
    name: String,
    /// `None` for a file.
    children: Option<Rc<[Self]>>,
}

impl TreeNode {
    #[must_use]
    pub fn file(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            children: None,
        }
    }

    #[must_use]
    pub fn folder(name: impl Into<String>, children: impl IntoIterator<Item = Self>) -> Self {
        Self {
            name: name.into(),
            children: Some(children.into_iter().collect()),
        }
    }
}

/// A node in view.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TreeRow {
    /// The names from the root down, joined by `/`.
    pub path: String,
    pub name: String,
    pub depth: usize,
    /// Whether a folder is open; `None` for a file.
    pub open: Option<bool>,
}

/// The nodes in view, in order: those whose folders are all in `open`.
#[must_use]
pub fn visible_rows(nodes: &[TreeNode], open: &BTreeSet<String>) -> Vec<TreeRow> {
    fn add(
        nodes: &[TreeNode],
        open: &BTreeSet<String>,
        parent: &str,
        depth: usize,
        rows: &mut Vec<TreeRow>,
    ) {
        for node in nodes {
            let path = if parent.is_empty() {
                node.name.clone()
            } else {
                format!("{parent}/{}", node.name)
            };
            let is_open = node.children.as_ref().map(|_| open.contains(&path));
            rows.push(TreeRow {
                path: path.clone(),
                name: node.name.clone(),
                depth,
                open: is_open,
            });
            if let Some(children) = node.children.as_ref().filter(|_| is_open == Some(true)) {
                add(children, open, &path, depth + 1, rows);
            }
        }
    }
    let mut rows = Vec::new();
    add(nodes, open, "", 0, &mut rows);
    rows
}

type OnSelect = Rc<dyn Fn(&str)>;

/// A tree bound to signals you own: the paths of the open folders, and the
/// path of the selected file or folder.
///
/// A path is the names from the root
/// down, joined by `/`, so names next to each other must differ.
///
/// The tree has one Tab stop. Up, Down, Home and End move; Right opens a
/// folder and then goes into it; Left closes it and then goes to its parent;
/// Enter and Space select, and open or close a folder.
#[derive(Clone)]
pub struct FileTree {
    label: String,
    nodes: Rc<[TreeNode]>,
    open: Signal<BTreeSet<String>>,
    selected: Signal<Option<String>>,
    on_select: Option<OnSelect>,
}

/// The state one mounted tree keeps between builds.
struct Local {
    focus: RefCell<HashMap<String, FocusNode>>,
    /// The row Tab goes to: the last one focused.
    current: Signal<Option<String>>,
}

impl FileTree {
    /// `label` is the accessible name.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        nodes: impl IntoIterator<Item = TreeNode>,
        open: Signal<BTreeSet<String>>,
        selected: Signal<Option<String>>,
    ) -> Self {
        Self {
            label: label.into(),
            nodes: nodes.into_iter().collect(),
            open,
            selected,
            on_select: None,
        }
    }

    /// Called with the path the user selects.
    #[must_use]
    pub fn on_select(mut self, callback: impl Fn(&str) + 'static) -> Self {
        self.on_select = Some(Rc::new(callback));
        self
    }

    fn set_open(&self, path: &str, open: bool) {
        self.open.update(|paths| {
            if open {
                paths.insert(path.into());
            } else {
                paths.remove(path);
            }
        });
    }

    fn press(&self, row: &TreeRow) {
        if let Some(open) = row.open {
            self.set_open(&row.path, !open);
        }
        self.selected.set(Some(row.path.clone()));
        if let Some(on_select) = &self.on_select {
            on_select(&row.path);
        }
    }

    /// The row a key moves to, or `None` when it does something else.
    fn on_key(&self, rows: &[TreeRow], index: usize, code: Code, rtl: bool) -> Option<usize> {
        let row = &rows[index];
        let (into, out) = if rtl {
            (Code::ArrowLeft, Code::ArrowRight)
        } else {
            (Code::ArrowRight, Code::ArrowLeft)
        };
        let last = rows.len() - 1;
        match code {
            Code::ArrowUp => Some(index.saturating_sub(1)),
            Code::ArrowDown => Some((index + 1).min(last)),
            Code::Home => Some(0),
            Code::End => Some(last),
            code if code == into => match row.open {
                Some(false) => {
                    self.set_open(&row.path, true);
                    Some(index)
                }
                Some(true)
                    if rows
                        .get(index + 1)
                        .is_some_and(|next| next.depth > row.depth) =>
                {
                    Some(index + 1)
                }
                _ => Some(index),
            },
            code if code == out => {
                if row.open == Some(true) {
                    self.set_open(&row.path, false);
                    return Some(index);
                }
                let parent = rows[..index]
                    .iter()
                    .rposition(|other| other.depth < row.depth);
                Some(parent.unwrap_or(index))
            }
            _ => None,
        }
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let rtl = Directionality::maybe_of(context) == Some(TextDirection::Rtl);
        let rows: Rc<[TreeRow]> = visible_rows(&self.nodes, &self.open.get()).into();
        let nodes: Rc<[FocusNode]> = {
            let mut focus = local.focus.borrow_mut();
            focus.retain(|path, _| rows.iter().any(|row| row.path == *path));
            rows.iter()
                .map(|row| focus.entry(row.path.clone()).or_default().clone())
                .collect()
        };
        let (current, selected) = (local.current.get(), self.selected.get());
        let find = |path: &Option<String>| {
            rows.iter()
                .position(|row| path.as_ref().is_some_and(|path| *path == row.path))
        };
        let stop = find(&current).or_else(|| find(&selected)).unwrap_or(0);
        let items = rows.iter().enumerate().map(|(index, row)| {
            let chosen = selected.as_ref() == Some(&row.path);
            let (shown, open) = (row.clone(), row.open);
            let (press, pressed, at) = (self.clone(), row.clone(), local.current.clone());
            let (tree, rows, focus) = (self.clone(), rows.clone(), nodes.clone());
            let moved = local.current.clone();
            Pressable::new(row.name.clone(), move |theme, state| {
                draw(theme, &shown, chosen || state.hovered, rtl)
            })
            .focus_node(nodes[index].clone())
            .skip_traversal(index != stop)
            .semantics(move |semantics| {
                let semantics = semantics.role(SemanticRole::ListItem).selected(chosen);
                match open {
                    Some(open) => semantics.expanded(open),
                    None => semantics,
                }
            })
            .on_key(move |event| {
                let Some(next) = tree.on_key(&rows, index, event.code, rtl) else {
                    return false;
                };
                moved.set(Some(rows[next].path.clone()));
                focus[next].request_focus();
                true
            })
            .on_press(move || {
                at.set(Some(pressed.path.clone()));
                press.press(&pressed);
            })
            .into()
        });
        Semantics::new(
            Column::new(items.collect::<Vec<Widget>>())
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch),
        )
        .role(SemanticRole::List)
        .label(self.label.clone())
        .container(true)
        .explicit_child_nodes(true)
        .into()
    }
}

fn draw(theme: &Theme, row: &TreeRow, highlighted: bool, rtl: bool) -> Widget {
    const INDENT: f32 = 16.0;
    let (fill, color) = if highlighted {
        (theme.accent, theme.accent_foreground)
    } else {
        (Color::TRANSPARENT, theme.foreground)
    };
    let mark = match row.open {
        Some(true) => icon(Glyph::ChevronDown, INDENT, color),
        Some(false) if rtl => Transform::new(
            AffineTransform::scale_non_uniform(-1.0, 1.0),
            icon(Glyph::ChevronRight, INDENT, color),
        )
        .alignment(Alignment::CENTER)
        .into(),
        Some(false) => icon(Glyph::ChevronRight, INDENT, color),
        None => SizedBox::shrink().width(INDENT).into(),
    };
    let mut parts: Vec<Widget> = (0..row.depth)
        .map(|_| SizedBox::shrink().width(INDENT).into())
        .collect();
    parts.push(mark);
    parts.push(
        Flexible::new(
            Text::new(row.name.clone())
                .style(Theme::text(color))
                .max_lines(Some(1)),
        )
        .into(),
    );
    Container::new()
        .height(28.0)
        .padding(EdgeInsets::symmetric(8.0, 0.0))
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border_radius(BorderRadius::circular(theme.radius - 2.0)),
        )
        .child(Row::new(parts).spacing(4.0))
        .into()
}

impl From<FileTree> for Widget {
    fn from(value: FileTree) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Local {
                focus: RefCell::default(),
                current: Signal::new(None),
            },
            move |local, context| value.build(local, context),
            |_| {},
        )
    }
}
```
