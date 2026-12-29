# Theme

The colours, type sizes and corner radius every component draws from.

```sh
cargo incular add theme
```

- Works with incular 0.1.6

## ui/theme.rs

```rust
//! The colours, type sizes and corner radius every component draws from.
//!
//! This is the file to edit to make the components yours: change a colour
//! here and every component follows. [`Theme::scope`] sets the theme of a
//! subtree; without one, components use [`Theme::light`].

use incular::{prelude::*, text::FontFamily, widgets::BuildContext};

/// A complete set of design tokens.
///
/// Colours come in pairs: text and icons on `card` use `card_foreground`,
/// and so on. Each pair keeps the 4.5:1 contrast body text needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub background: Color,
    pub foreground: Color,
    pub card: Color,
    pub card_foreground: Color,
    pub popover: Color,
    pub popover_foreground: Color,
    pub primary: Color,
    pub primary_foreground: Color,
    pub secondary: Color,
    pub secondary_foreground: Color,
    pub muted: Color,
    pub muted_foreground: Color,
    /// The highlight behind hovered and keyboard-selected items.
    pub accent: Color,
    pub accent_foreground: Color,
    pub destructive: Color,
    pub destructive_foreground: Color,
    pub border: Color,
    /// The outline of text fields and other form controls.
    pub input: Color,
    /// The keyboard focus indicator.
    pub ring: Color,
    /// The corner radius of buttons and fields; other shapes derive from it.
    pub radius: f32,
}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

impl Theme {
    #[must_use]
    pub const fn light() -> Self {
        Self {
            background: hex(0xff_ff_ff),
            foreground: hex(0x09_09_0b),
            card: hex(0xff_ff_ff),
            card_foreground: hex(0x09_09_0b),
            popover: hex(0xff_ff_ff),
            popover_foreground: hex(0x09_09_0b),
            primary: hex(0x18_18_1b),
            primary_foreground: hex(0xfa_fa_fa),
            secondary: hex(0xf4_f4_f5),
            secondary_foreground: hex(0x18_18_1b),
            muted: hex(0xf4_f4_f5),
            muted_foreground: hex(0x63_63_6b),
            accent: hex(0xf4_f4_f5),
            accent_foreground: hex(0x18_18_1b),
            destructive: hex(0xc8_1e_1e),
            destructive_foreground: hex(0xff_ff_ff),
            border: hex(0xe4_e4_e7),
            input: hex(0x8b_8b_94),
            ring: hex(0x3b_82_f6),
            radius: 8.0,
        }
    }

    #[must_use]
    pub const fn dark() -> Self {
        Self {
            background: hex(0x09_09_0b),
            foreground: hex(0xfa_fa_fa),
            card: hex(0x18_18_1b),
            card_foreground: hex(0xfa_fa_fa),
            popover: hex(0x18_18_1b),
            popover_foreground: hex(0xfa_fa_fa),
            primary: hex(0xe4_e4_e7),
            primary_foreground: hex(0x18_18_1b),
            secondary: hex(0x27_27_2a),
            secondary_foreground: hex(0xfa_fa_fa),
            muted: hex(0x27_27_2a),
            muted_foreground: hex(0xa1_a1_aa),
            accent: hex(0x27_27_2a),
            accent_foreground: hex(0xfa_fa_fa),
            destructive: hex(0xc8_1e_1e),
            destructive_foreground: hex(0xff_ff_ff),
            border: hex(0x27_27_2a),
            input: hex(0x71_71_7a),
            ring: hex(0x60_a5_fa),
            radius: 8.0,
        }
    }

    /// The theme of the nearest [`Theme::scope`]. The caller rebuilds when it
    /// changes.
    #[must_use]
    pub fn of(context: &BuildContext<'_>) -> Self {
        context.depend_on::<Self>().unwrap_or_default()
    }

    /// Gives `child`, usually the whole app, this theme.
    ///
    /// Around the whole app it also paints the theme's background, and adds
    /// the focus scope that lets focus go back to where it was when a dialog
    /// or popover closes.
    #[must_use]
    pub fn scope(self, child: impl Into<Widget>) -> Widget {
        let child = child.into();
        let background = self.background;
        self.provide(Widget::with_mounted_value_and_deactivate(
            FocusScopeNode::new,
            move |scope, context| {
                if Focus::maybe_of_context(context, true, false).is_some() {
                    return child.clone();
                }
                let page = Container::new().color(background).child(child.clone());
                FocusScope::new(page).node(scope.clone()).into()
            },
            |_| {},
        ))
    }

    /// Gives `child` this theme and nothing else, for content that another
    /// part of the app hosts.
    #[must_use]
    pub fn provide(self, child: impl Into<Widget>) -> Widget {
        Widget::environment_scope(self, child.into())
    }

    /// Body text in `color`.
    #[must_use]
    pub fn text(color: Color) -> TextStyle {
        TextStyle::new()
            .font_size(14.0)
            .line_height_absolute(20.0)
            .color(color)
    }

    /// Labels: body text with medium weight.
    #[must_use]
    pub fn label(color: Color) -> TextStyle {
        Self::text(color).font_weight(FontWeight::MEDIUM)
    }

    /// Captions, badges and other small text.
    #[must_use]
    pub fn small(color: Color) -> TextStyle {
        TextStyle::new()
            .font_size(12.0)
            .line_height_absolute(16.0)
            .color(color)
    }

    /// The heading of a card or dialog.
    #[must_use]
    pub fn title(color: Color) -> TextStyle {
        TextStyle::new()
            .font_size(16.0)
            .line_height_absolute(24.0)
            .font_weight(FontWeight::SEMI_BOLD)
            .color(color)
    }

    /// `style` in letters that are all as wide, as for code.
    ///
    /// They are of the font that the app has registered as `Mono` with
    /// `register_application_font_as`, or else of the system's. Browsers have
    /// none, so an app for the web needs to register one.
    #[must_use]
    pub fn mono(style: TextStyle) -> TextStyle {
        style
            .family(FontFamily::named("Mono"))
            .fallback_family(FontFamily::Monospace)
    }

    /// Text that warns of a destructive action, on `popover` or `accent`.
    #[must_use]
    pub fn destructive_text(&self) -> Color {
        // The solid destructive red is too dark for text on a dark surface.
        if self.popover_foreground.red > self.popover.red {
            mix(self.destructive, self.popover_foreground, 50)
        } else {
            self.destructive
        }
    }

    /// The shadow under menus, popovers and dialogs.
    #[must_use]
    pub fn elevation() -> [BoxShadow; 2] {
        [
            BoxShadow::new(Color::rgba(0, 0, 0, 26), Offset::new(0.0, 4.0), 12.0, 0.0),
            BoxShadow::new(Color::rgba(0, 0, 0, 20), Offset::new(0.0, 2.0), 4.0, 0.0),
        ]
    }

    /// The box around floating content such as a menu.
    #[must_use]
    pub fn popover_decoration(&self) -> BoxDecoration {
        BoxDecoration::new()
            .color(self.popover)
            .border(Border::new(1.0, self.border))
            .border_radius(BorderRadius::circular(self.radius))
            .box_shadow(Self::elevation())
    }

    /// The background of selected text.
    #[must_use]
    pub const fn selection(&self) -> Color {
        Color::rgba(self.ring.red, self.ring.green, self.ring.blue, 90)
    }
}

/// `over` painted on `under` at `percent` opacity: the hover and pressed
/// shades of a solid colour.
#[must_use]
pub fn mix(under: Color, over: Color, percent: u8) -> Color {
    let percent = u16::from(percent.min(100));
    let channel = |under: u8, over: u8| {
        let sum = u16::from(under) * (100 - percent) + u16::from(over) * percent;
        // An average of two bytes is a byte.
        u8::try_from((sum + 50) / 100).unwrap_or(u8::MAX)
    };
    Color::rgba(
        channel(under.red, over.red),
        channel(under.green, over.green),
        channel(under.blue, over.blue),
        channel(under.alpha, over.alpha),
    )
}

/// An opaque colour from `0xRRGGBB`.
#[must_use]
pub const fn hex(rgb: u32) -> Color {
    Color::from_argb32(0xff00_0000 | rgb)
}
```
