//! Outlines of scene paths, each built once and drawn again wherever and whenever a scene shows it ([UI-SCENE]): a
//! letter's outline is the same on every frame and at every place.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::mem::discriminant;
use std::sync::Arc;

use crate::cabi::path::{geometry, Part, Point};
use crate::cabi::{self, FerroHandle};
use crate::scene::Step;

/// How a path is moved, then scaled: `(x + dx) * scale`.
pub type Moved = (f32, f32, f32);
pub const UNMOVED: Moved = (0.0, 0.0, 1.0);

/// Outlines kept before the ones no scene drew since are let go.
pub const KEPT: usize = 4096;

struct Outline {
    steps: Arc<Vec<Step>>,
    moved: Moved,
    geometry: FerroHandle,
}

type Outlines = HashMap<u64, Outline>;

thread_local! {
    /// The outlines drawn lately, and those drawn before them.
    static OUTLINES: RefCell<(Outlines, Outlines)> = RefCell::new((HashMap::new(), HashMap::new()));
}

/// Calls `visit` with every point that shapes `step`.
pub fn points(step: &Step, visit: &mut impl FnMut((f32, f32))) {
    match step {
        Step::Move(to) | Step::Line(to) | Step::Arc { to, .. } => visit(*to),
        Step::Curve(to, control) => [*control, *to].into_iter().for_each(visit),
        Step::Cubic(to, first, second) => [*first, *second, *to].into_iter().for_each(visit),
        Step::Polygon(corners, _) => corners.iter().copied().for_each(visit),
        Step::Close => {}
    }
}

fn key(steps: &[Step], (dx, dy, scale): Moved) -> u64 {
    let mut hasher = DefaultHasher::new();
    [dx, dy, scale].map(f32::to_bits).hash(&mut hasher);
    for step in steps {
        discriminant(step).hash(&mut hasher);
        points(step, &mut |(x, y)| hasher.write_u64((u64::from(x.to_bits()) << 32) | u64::from(y.to_bits())));
    }
    hasher.finish()
}

/// The geometry of `steps`, built the first time they are drawn; the cache keeps it.
pub fn outlined(steps: &Arc<Vec<Step>>, moved: Moved) -> FerroHandle {
    let key = key(steps, moved);
    OUTLINES.with(|outlines| {
        let (recent, earlier) = &mut *outlines.borrow_mut();
        let same = |outline: &Outline| outline.moved == moved && outline.steps == *steps;
        if let Some(found) = recent.get(&key).filter(|outline| same(outline)) {
            return found.geometry;
        }
        if recent.len() >= KEPT {
            forget(std::mem::replace(earlier, std::mem::take(recent)).into_values());
        }
        let outline = match earlier.remove(&key) {
            Some(found) if same(&found) => found,
            other => {
                forget(other);
                Outline { steps: steps.clone(), moved, geometry: geometry(&figures(steps, moved)) }
            }
        };
        let drawn = outline.geometry;
        forget(recent.insert(key, outline));
        drawn
    })
}

/// Releases outlines; a recorded picture that still shows one holds its own reference.
fn forget(outlines: impl IntoIterator<Item = Outline>) {
    for outline in outlines {
        cabi::release(outline.geometry);
    }
}

/// A box whose four corners are rounded alike.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoundedBox {
    pub corner: (f32, f32),
    pub size: (f32, f32),
    pub radius: f32,
}

/// The rounded box `steps` draw clockwise from the end of its top left corner, when they draw one.
pub fn rounded_box(steps: &[Step]) -> Option<RoundedBox> {
    let [Step::Move(start), Step::Line(top), first, Step::Line(side), second, Step::Line(bottom), third, Step::Line(back), fourth, Step::Close] =
        steps
    else {
        return None;
    };
    let radius = turn(first)?.0;
    let (left, above, right, below) = (back.0, start.1, side.0, bottom.1);
    let drawn = [*start, *top, *side, *bottom, *back];
    let boxed = [(left + radius, above), (right - radius, above), (right, below - radius), (left + radius, below), (left, above + radius)];
    let corners = [(right, above + radius), (right - radius, below), (left, below - radius), (left + radius, above)];
    let turned = [first, second, third, fourth].iter().zip(corners).all(|(step, corner)| {
        turn(step).is_some_and(|(round, to)| near(round, radius) && near_point(to, corner))
    });
    let size = (right - left, below - above);
    let whole = size.0 >= 0.0 && size.1 >= 0.0 && turned && drawn.into_iter().zip(boxed).all(|(at, corner)| near_point(at, corner));
    whole.then_some(RoundedBox { corner: (left, above), size, radius })
}

/// The radius and end of a clockwise quarter turn.
fn turn(step: &Step) -> Option<(f32, (f32, f32))> {
    match step {
        Step::Arc { radii, large: false, sweep: true, to, .. } if near(radii.0, radii.1) => Some((radii.0, *to)),
        _ => None,
    }
}

/// Whether two lengths are the same but for how the application rounded them.
fn near(left: f32, right: f32) -> bool {
    (left - right).abs() < 0.005
}

fn near_point(left: (f32, f32), right: (f32, f32)) -> bool {
    near(left.0, right.0) && near(left.1, right.1)
}

/// How many outlines are kept.
#[cfg(all(test, not(app_dll)))]
pub(crate) fn kept() -> usize {
    OUTLINES.with(|outlines| outlines.borrow().0.len() + outlines.borrow().1.len())
}

/// Figures under construction: a step that draws before any figure began starts one at the origin.
#[derive(Default)]
struct Figures {
    parts: Vec<Part>,
    open: bool,
}

impl Figures {
    fn begin(&mut self, at: Point) {
        self.end(false);
        self.parts.push(Part::Begin(at));
        self.open = true;
    }

    fn draw(&mut self, part: Part) {
        if !self.open {
            self.begin((0.0, 0.0));
        }
        self.parts.push(part);
    }

    fn end(&mut self, closed: bool) {
        if self.open {
            self.parts.push(Part::End { closed });
            self.open = false;
        }
    }

    fn polygon(&mut self, corners: &[(f32, f32)], closed: bool, at: impl Fn((f32, f32)) -> Point) {
        if let Some((first, rest)) = corners.split_first() {
            self.begin(at(*first));
            self.parts.extend(rest.iter().map(|corner| Part::Line(at(*corner))));
            self.end(closed);
        }
    }
}

/// The figures `steps` draw, moved and scaled.
pub fn figures(steps: &[Step], (dx, dy, scale): Moved) -> Vec<Part> {
    let at = |(x, y): (f32, f32)| (f64::from((x + dx) * scale), f64::from((y + dy) * scale));
    let mut figures = Figures::default();
    for step in steps {
        match step {
            Step::Move(to) => figures.begin(at(*to)),
            Step::Line(to) => figures.draw(Part::Line(at(*to))),
            Step::Curve(to, control) => figures.draw(Part::Quadratic { control: at(*control), to: at(*to) }),
            Step::Cubic(to, first, second) => {
                figures.draw(Part::Cubic { first: at(*first), second: at(*second), to: at(*to) });
            }
            Step::Arc { radii, rotation, large, sweep, to } => figures.draw(Part::Arc {
                radii: (f64::from(radii.0 * scale), f64::from(radii.1 * scale)),
                rotation: f64::from(*rotation),
                large: *large,
                clockwise: *sweep,
                to: at(*to),
            }),
            Step::Polygon(corners, closed) => figures.polygon(corners, *closed, at),
            Step::Close => figures.end(true),
        }
    }
    figures.end(false);
    figures.parts
}
