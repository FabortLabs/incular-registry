//! Drives a widget the way a window does: laid out, painted, clicked and
//! typed into, on a clock the test controls.

use incular::{
    core::KeyboardKey,
    foundation::FlutterError,
    platform::{PhysicalSize, WindowMetrics},
    prelude::*,
    runtime::{BuildContext, Runtime},
    semantics::{Role, SemanticAction, SemanticActionKind, SemanticNode},
};
use incular_registry_components::ui::theme::Theme;
use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

pub fn center(bounds: Rect) -> Offset {
    Offset::new(
        bounds.origin.x + bounds.size.width / 2.0,
        bounds.origin.y + bounds.size.height / 2.0,
    )
}

/// The width and height of a window.
pub type Window = [u16; 2];

/// Runs `operation`, and fails for what the framework would only write to the
/// console, such as a panic in a builder, which it draws an error instead of.
fn noticing<T>(operation: impl FnOnce() -> T) -> T {
    let errors = Rc::new(RefCell::new(Vec::new()));
    let noticed = errors.clone();
    let result = FlutterError::with_error_handler(
        move |details| noticed.borrow_mut().push(details.to_string()),
        operation,
    );
    let errors = errors.take();
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    result
}

pub struct Harness {
    pub runtime: Runtime,
    pub size: Size,
    now: Instant,
}

impl Harness {
    /// Shows `content` centered in a 640 by 480 window.
    pub fn new(theme: Theme, content: impl Into<Widget>) -> Self {
        Self::sized(theme, [640, 480], Center::new(content))
    }

    /// Shows `content` in a `window`.
    pub fn sized(theme: Theme, window: Window, content: impl Into<Widget>) -> Self {
        let content = content.into();
        Self::from_build(window, move || theme.scope(content.clone()))
    }

    /// Shows what `build` returns, rebuilt when a signal it reads changes.
    pub fn from_build(window: Window, build: impl Fn() -> Widget + 'static) -> Self {
        Self::from_app(window, move |_| build())
    }

    /// Shows what `build` returns for the context of its app.
    pub fn from_app(
        [width, height]: Window,
        build: impl Fn(&BuildContext) -> Widget + 'static,
    ) -> Self {
        let mut runtime = Application::new(move |context| {
            Directionality::new(TextDirection::Ltr, build(context)).into()
        })
        .expect("the app builds")
        .into_runtime();
        runtime.update_window_metrics(WindowMetrics::new(
            PhysicalSize::new(width.into(), height.into()),
            1.0,
        ));
        runtime.tree_mut().set_semantics_enabled(true);
        let mut harness = Self {
            runtime,
            size: Size::new(width.into(), height.into()),
            now: Instant::now(),
        };
        harness.settle();
        harness
    }

    /// Asks for less motion, as a setting of the system does.
    pub fn reduce_motion(&mut self) {
        let mut environment = self.runtime.environment();
        environment.reduced_motion = true;
        self.runtime.set_environment(environment);
        self.settle();
    }

    /// Moves the clock on and draws one frame.
    pub fn advance(&mut self, duration: Duration) {
        self.now += duration;
        let (runtime, size, now) = (&mut self.runtime, self.size, self.now);
        noticing(|| runtime.run_frame_at(Constraints::tight(size), now))
            .expect("the frame lays out");
    }

    /// Runs frames until animations and focus changes are done.
    pub fn settle(&mut self) {
        for _ in 0..40 {
            self.advance(Duration::from_millis(16));
        }
    }

    fn input(&mut self, event: InputEvent) {
        let (runtime, now) = (&mut self.runtime, self.now);
        let _ = noticing(|| runtime.handle_input_at(event, now));
        self.advance(Duration::from_millis(16));
    }

    pub fn move_to(&mut self, position: Offset) {
        self.input(InputEvent::Pointer {
            phase: PointerPhase::Move,
            position,
        });
    }

    pub fn press_at(&mut self, position: Offset) {
        self.move_to(position);
        self.input(InputEvent::Pointer {
            phase: PointerPhase::Down,
            position,
        });
    }

    pub fn release_at(&mut self, position: Offset) {
        self.input(InputEvent::Pointer {
            phase: PointerPhase::Up,
            position,
        });
        self.settle();
    }

    pub fn click_at(&mut self, position: Offset) {
        self.press_at(position);
        self.release_at(position);
    }

    /// Presses and releases the secondary mouse button.
    pub fn right_click_at(&mut self, position: Offset) {
        for (phase, buttons) in [
            (PointerPhase::Down, SECONDARY_POINTER_BUTTON),
            (PointerPhase::Up, 0),
        ] {
            self.input(InputEvent::PointerWithMetadata {
                pointer: 1,
                device: 1,
                kind: PointerDeviceKind::Mouse,
                buttons,
                button: Some(SECONDARY_POINTER_BUTTON),
                sample: PointerSampleMetadata::default(),
                phase,
                position,
            });
        }
        self.settle();
    }

    /// Presses at `from`, moves to `to` in steps and releases.
    pub fn drag(&mut self, from: Offset, to: Offset) {
        const STEPS: u8 = 10;
        self.press_at(from);
        for step in 1..=STEPS {
            let part = f32::from(step) / f32::from(STEPS);
            self.move_to(Offset::new(
                (to.x - from.x).mul_add(part, from.x),
                (to.y - from.y).mul_add(part, from.y),
            ));
        }
        self.release_at(to);
    }

    /// Turns the mouse wheel at `position`; up when `amount` is negative.
    pub fn wheel(&mut self, position: Offset, amount: f32) {
        self.input(InputEvent::ScrollAt {
            position,
            delta: Offset::new(0.0, amount),
        });
        self.settle();
    }

    /// Rests the pointer at `position` until hints show.
    pub fn hover_at(&mut self, position: Offset) {
        self.move_to(position);
        self.advance(Duration::from_millis(500));
        self.settle();
    }

    /// Clicks the control with this role and accessible name.
    pub fn click(&mut self, role: Role, label: &str) {
        let center = center(self.node(role, label).bounds);
        self.click_at(center);
    }

    pub fn key(&mut self, code: Code) {
        self.key_as(code, &KeyboardKey::default(), Modifiers::empty());
    }

    pub fn shift_tab(&mut self) {
        self.key_as(Code::Tab, &KeyboardKey::default(), Modifiers::SHIFT);
    }

    /// Selects all the text of the focused field.
    pub fn select_all(&mut self) {
        let modifier = if cfg!(target_os = "macos") {
            Modifiers::META
        } else {
            Modifiers::CONTROL
        };
        let key = KeyboardKey::Character("a".into());
        self.key_as(Code::KeyA, &key, modifier);
    }

    /// Presses the key that types `character`.
    pub fn character(&mut self, code: Code, character: &str) {
        self.key_as(
            code,
            &KeyboardKey::Character(character.into()),
            Modifiers::empty(),
        );
    }

    pub fn key_as(&mut self, code: Code, key: &KeyboardKey, modifiers: Modifiers) {
        for state in [KeyState::Down, KeyState::Up] {
            self.input(InputEvent::Key(KeyboardEvent {
                state,
                key: key.clone(),
                code,
                modifiers,
                ..KeyboardEvent::default()
            }));
        }
        self.settle();
    }

    /// Repeats a held key without releasing it.
    pub fn hold(&mut self, code: Code, repeats: usize) {
        for index in 0..=repeats {
            self.input(InputEvent::Key(KeyboardEvent {
                state: KeyState::Down,
                code,
                repeat: index > 0,
                ..KeyboardEvent::default()
            }));
        }
        self.settle();
    }

    pub fn text(&mut self, text: &str) {
        self.input(InputEvent::Text(text.into()));
        self.settle();
    }

    /// Activates a control the way a screen reader does.
    pub fn activate(&mut self, role: Role, label: &str) -> bool {
        let id = self.node(role, label).id;
        let activated = self
            .runtime
            .dispatch_semantic_action(id, SemanticAction::Activate);
        self.settle();
        activated
    }

    pub fn find(&self, role: Role, label: &str) -> Option<&SemanticNode> {
        self.nodes()
            .find(|node| node.role == role && node.label.as_deref() == Some(label))
    }

    pub fn node(&self, role: Role, label: &str) -> &SemanticNode {
        self.find(role, label)
            .unwrap_or_else(|| panic!("no {role:?} named {label:?} in\n{}", self.dump()))
    }

    pub fn nodes(&self) -> impl Iterator<Item = &SemanticNode> {
        self.runtime.tree().semantics().iter().map(|(_, node)| node)
    }

    /// The accessible name of the focused control.
    pub fn focused(&self) -> Option<&str> {
        self.nodes()
            .find(|node| node.state.focused)
            .and_then(|node| node.label.as_deref())
    }

    pub fn dump(&self) -> String {
        let nodes: Vec<String> = self
            .nodes()
            .map(|node| {
                format!(
                    "{:?} {:?} {:?} focused={} activates={}",
                    node.role,
                    node.label,
                    node.bounds,
                    node.state.focused,
                    node.supports_action(SemanticActionKind::Activate),
                )
            })
            .collect();
        nodes.join("\n")
    }
}
