# Clipboard

The clipboard, for widgets that copy.

```sh
cargo incular add clipboard
```

- Works with incular 0.1.6

## ui/clipboard.rs

```rust
//! The clipboard, for widgets that copy.

use incular::{
    prelude::*,
    runtime::{self, UiDispatcher},
    widgets::BuildContext,
};
use std::sync::{Arc, OnceLock};

/// Writes text to the clipboard of the system.
#[derive(Clone, Default)]
pub struct Clipboard(Option<Arc<OnceLock<UiDispatcher>>>);

impl Clipboard {
    /// Lets everything in `child`, usually the whole app, use the clipboard.
    /// `context` is what `Application::new` gives its closure.
    #[must_use]
    pub fn scope(context: &runtime::BuildContext, child: impl Into<Widget>) -> Widget {
        let window = Arc::new(OnceLock::new());
        let found = window.clone();
        context.dispatch(move |runtime| {
            found.get_or_init(|| runtime.dispatcher());
        });
        // Each one writes to the same clipboard.
        Widget::environment_scope_with_notification(Self(Some(window)), child.into(), |_, _| false)
    }

    /// The one of the nearest [`Clipboard::scope`].
    #[must_use]
    pub fn of(context: &BuildContext<'_>) -> Self {
        context.depend_on::<Self>().unwrap_or_default()
    }

    /// Whether there was a clipboard to write to.
    #[must_use]
    pub fn write(&self, text: &str) -> bool {
        let Some(window) = self.0.as_ref().and_then(|window| window.get()) else {
            return false;
        };
        let text = text.to_owned();
        window.dispatch(move |runtime| runtime.set_clipboard_text(text));
        true
    }
}
```
