//! A fogged window in the rain. Wipe it with the pointer.

use super::super::{
    drawing::{fade, filling, scatter, square},
    letters::position,
    motion::Looping,
    theme::Theme,
};
use incular::{
    painting::{GradientStops, LinearGradient, RadialGradient},
    prelude::*,
    rendering::CanvasLayerPaint,
    widgets::ImageFiltered,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

/// Paints what is behind the window.
type Scene = Rc<dyn Fn(&mut Canvas, Size)>;

/// As large as its parent, for behind a page. Every drop shows the scene
/// upside down, as real ones do, so `scene` is painted many times: keep it to
/// a few dozen shapes, or to one image.
#[derive(Clone)]
pub struct RainWindow {
    scene: Scene,
    child: Widget,
    rain: f32,
    fog: f32,
}

impl RainWindow {
    /// `child` goes in front of the glass.
    #[must_use]
    pub fn new(scene: impl Fn(&mut Canvas, Size) + 'static, child: impl Into<Widget>) -> Self {
        Self {
            scene: Rc::new(scene),
            child: child.into(),
            rain: 0.5,
            fog: 0.45,
        }
    }

    /// How hard it rains, from 0 to 1. Defaults to 0.5.
    #[must_use]
    pub const fn rain(mut self, rain: f32) -> Self {
        self.rain = rain.clamp(0.0, 1.0);
        self
    }

    /// How much the fog hides, from 0 to 1. Defaults to 0.45.
    #[must_use]
    pub const fn fog(mut self, fog: f32) -> Self {
        self.fog = fog.clamp(0.0, 1.0);
        self
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Drop {
    at: Offset,
    radius: f32,
    /// Down, in pixels a second. A drop that runs is taller.
    speed: f32,
}

#[derive(Clone, Copy, PartialEq)]
struct Wipe {
    from: Offset,
    to: Offset,
    /// In seconds.
    age: f32,
}

/// How long it takes until there is fog again, in seconds.
const FOG_BACK: f32 = 8.0;
/// A drop this large is heavy enough to run.
const HEAVY: f32 = 7.5;

#[derive(Default)]
struct World {
    drops: RefCell<Vec<Drop>>,
    wipes: RefCell<Vec<Wipe>>,
    hand: Cell<Option<Offset>>,
    clock: Cell<Option<f32>>,
    /// Counts the random numbers, and what is left of the next drop.
    seed: Cell<u16>,
    due: Cell<f32>,
}

impl World {
    fn random(&self) -> f32 {
        let seed = self.seed.get().wrapping_add(1);
        self.seed.set(seed);
        scatter(seed)
    }

    fn step(&self, time: f32, rain: f32, size: Size) {
        // Heavier rain leaves more drops on the glass.
        let most = rain.mul_add(110.0, 30.0);
        let mut drops = self.drops.borrow_mut();
        let due = rain.mul_add(26.0, 1.0).mul_add(time, self.due.get());
        self.due.set(due.fract());
        for new in 1..=30_u8 {
            if f32::from(new) <= due && position(drops.len()) < most {
                let at = Offset::new(self.random() * size.width, self.random() * size.height);
                let radius = self.random().powi(3).mul_add(5.0, 1.8);
                drops.push(Drop {
                    at,
                    radius,
                    speed: 0.0,
                });
            }
        }
        let mut trails = Vec::new();
        for drop in drops.iter_mut() {
            if drop.radius > HEAVY {
                // It sticks a little, and then goes on.
                let pull = self
                    .random()
                    .mul_add(520.0, drop.radius.mul_add(14.0, -190.0));
                drop.speed = pull.mul_add(time, drop.speed).clamp(20.0, 320.0);
                drop.at.y = drop.speed.mul_add(time, drop.at.y);
                if self.random() < time * 9.0 {
                    let radius = self.random().mul_add(1.4, 1.0);
                    drop.radius = radius.mul_add(-0.12, drop.radius);
                    let away = drop.radius.mul_add(-1.6, drop.at.y);
                    trails.push(Drop {
                        at: Offset::new(drop.at.x, away),
                        radius,
                        speed: 0.0,
                    });
                }
            } else {
                drop.speed = 0.0;
                drop.radius = time.mul_add(0.12, drop.radius);
            }
        }
        drops.extend(trails);
        // The larger of two that touch takes the other in.
        drops.sort_by(|one, other| other.radius.total_cmp(&one.radius));
        let mut kept: Vec<Drop> = Vec::with_capacity(drops.len());
        for drop in drops.iter() {
            let taken = kept.iter_mut().find(|other| {
                let far = (other.at.x - drop.at.x).hypot(other.at.y - drop.at.y);
                far < (other.radius + drop.radius) * 0.9
            });
            if let Some(other) = taken {
                let whole = other.radius.powi(3) + drop.radius.powi(3);
                other.radius = whole.cbrt().min(14.0);
            } else if drop.at.y < size.height + 20.0 {
                kept.push(*drop);
            }
        }
        *drops = kept;
        let mut wipes = self.wipes.borrow_mut();
        for wipe in wipes.iter_mut() {
            wipe.age += time;
        }
        wipes.retain(|wipe| wipe.age < FOG_BACK);
    }

    fn advance(&self, phase: f32, rain: f32, size: Size) {
        let Some(last) = self.clock.replace(Some(phase)) else {
            // It has rained for a while when it is first seen.
            for _ in 0..240 {
                self.step(1.0 / 15.0, rain, size);
            }
            return;
        };
        let time = ((phase - last).rem_euclid(1.0) * CLOCK.as_secs_f32()).min(0.05);
        if time > 0.0 {
            self.step(time, rain, size);
        }
    }

    /// Wipes from where the pointer was to where it is.
    fn wipe(&self, to: Offset) {
        const MOST: usize = 160;
        let from = self.hand.replace(Some(to)).unwrap_or(to);
        if (to.x - from.x).hypot(to.y - from.y) < 1.0 {
            return;
        }
        let mut wipes = self.wipes.borrow_mut();
        if wipes.len() >= MOST {
            wipes.remove(0);
        }
        wipes.push(Wipe { from, to, age: 0.0 });
        self.drops.borrow_mut().retain(|drop| {
            let far = (drop.at.x - to.x).hypot(drop.at.y - to.y);
            far > WIPE / 2.0
        });
    }
}

/// How wide the hand wipes.
const WIPE: f32 = 56.0;

/// One round of the clock.
const CLOCK: Duration = Duration::from_secs(60);

struct Glass {
    scene: Scene,
    drops: Vec<Drop>,
    wipes: Vec<Wipe>,
    fog: Color,
}

impl PartialEq for Glass {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.scene, &other.scene)
            && self.drops == other.drops
            && self.wipes == other.wipes
            && self.fog == other.fog
    }
}

fn draw(glass: &Glass, canvas: &mut Canvas, size: Size) {
    let all = Rect::from_origin_size(Offset::ZERO, size);
    canvas.draw_rect(all, &Paint::new().color(glass.fog));
    if !glass.wipes.is_empty() {
        // The scene as it is, but only where the glass was wiped.
        canvas.save_layer(Some(all), CanvasLayerPaint::default());
        (glass.scene)(canvas, size);
        let within = CanvasLayerPaint {
            blend_mode: BlendMode::DstIn,
            ..CanvasLayerPaint::default()
        };
        canvas.save_layer(Some(all), within);
        for wipe in &glass.wipes {
            let clear = ((FOG_BACK - wipe.age) / 3.0).clamp(0.0, 1.0);
            let paint = super::super::drawing::stroke(fade(Color::BLACK, clear), WIPE);
            canvas.draw_line(wipe.from, wipe.to, &paint);
        }
        canvas.restore();
        canvas.restore();
    }
    for drop in &glass.drops {
        water(glass, *drop, canvas, size);
    }
}

/// A drop is a small lens.
fn water(glass: &Glass, drop: Drop, canvas: &mut Canvas, size: Size) {
    let Drop { at, radius, speed } = drop;
    let tall = (speed / 320.0).mul_add(0.9, 1.05);
    let area = Rect::from_origin_size(
        Offset::new(at.x - radius, radius.mul_add(-tall, at.y)),
        Size::new(radius * 2.0, radius * 2.0 * tall),
    );
    if radius > 2.4 {
        let mut shape = Path::builder();
        shape.add_oval(area);
        canvas.save();
        canvas.clip_path(Arc::new(shape.build()), true);
        // It shows a third of the scene, upside down.
        let small = (radius * 6.0 / size.width.min(size.height)).min(1.0);
        canvas.translate(at.x, at.y);
        canvas.scale(-small);
        canvas.translate(-at.x, -at.y);
        (glass.scene)(canvas, size);
        canvas.restore();
    }
    let edge = [0.0, 0.0, 0.34].map(|dark| fade(Color::BLACK, dark));
    let edge = RadialGradient::new(at, radius * tall, GradientStops::even(&edge));
    canvas.draw_oval(area, &Paint::new().brush(edge));
    let top = Offset::new(at.x, area.origin.y);
    let foot = Offset::new(at.x, area.origin.y + area.size.height);
    let bright = [0.0, 0.05, 0.3].map(|light| fade(Color::WHITE, light));
    let bright = LinearGradient::new(top, foot, GradientStops::even(&bright));
    canvas.draw_oval(area, &Paint::new().brush(bright));
    let spot = Offset::new(
        radius.mul_add(-0.35, at.x),
        (radius * tall).mul_add(-0.42, at.y),
    );
    canvas.draw_oval(
        square(spot, radius * 0.2),
        &Paint::new().color(fade(Color::WHITE, 0.85)),
    );
}

impl From<RainWindow> for Widget {
    fn from(value: RainWindow) -> Self {
        Self::with_mounted_value(
            || Rc::new(World::default()),
            move |world, context| {
                let theme = Theme::of(context);
                let fog = theme.background.lerp_unclamped(theme.foreground, 0.12);
                let (own, world, fog) = (value.clone(), Rc::clone(world), fade(fog, value.fog));
                let shown = own.clone();
                // Blurred, as fog does.
                let behind = filling(Behind(Rc::clone(&own.scene)), |scene, canvas, size| {
                    (scene.0)(canvas, size);
                });
                // The blur is thin at the edges, where the sharp one fills in.
                let blurred = ImageFiltered::blur(6.0, behind.clone());
                let glass = LayoutBuilder::new(move |_, room| {
                    let size = Size::new(room.max_width(), room.max_height());
                    let (own, moving) = (own.clone(), Rc::clone(&world));
                    let glass = Looping::new(CLOCK, move |phase| {
                        moving.advance(phase, own.rain, size);
                        let glass = Glass {
                            scene: Rc::clone(&own.scene),
                            drops: moving.drops.borrow().clone(),
                            wipes: moving.wipes.borrow().clone(),
                            fog,
                        };
                        filling(glass, draw)
                    });
                    let (hover, leave) = (Rc::clone(&world), Rc::clone(&world));
                    MouseRegion::new(glass)
                        .on_hover(move |event| hover.wipe(event.local_position))
                        .on_exit(move |_| leave.hand.set(None))
                        .into()
                });
                let layers = Stack::new([
                    Self::from(Positioned::fill(behind)),
                    Positioned::fill(blurred).into(),
                    Positioned::fill(glass).into(),
                    Positioned::fill(shown.child).into(),
                ]);
                ClipRect::new(layers).into()
            },
        )
    }
}

/// A scene is compared by whether it is the same one.
struct Behind(Scene);

impl PartialEq for Behind {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
