//! Click the shape, Pip's challenge for 4 January 2027.
//! The rules and hints: https://johannescleve.com/challenges/2027-01-04-click-the-shape/

use std::f32::consts::PI;

/// A point on the screen, `x` to the right and `y` down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

/// What every shape on the screen can answer.
pub trait Shape {
    /// How much of the screen the shape covers.
    fn area(&self) -> f32;

    /// Whether `point` is on the shape. A point on its edge counts.
    fn contains(&self, point: Point) -> bool;
}

/// A circle around `centre`.
pub struct Circle {
    pub centre: Point,
    pub radius: f32,
}

/// A rectangle whose top left corner is at `corner`.
pub struct Rect {
    pub corner: Point,
    pub width: f32,
    pub height: f32,
}

impl Shape for Circle {
    fn area(&self) -> f32 {
        todo!()
    }

    fn contains(&self, point: Point) -> bool {
        todo!()
    }
}

impl Shape for Rect {
    fn area(&self) -> f32 {
        todo!()
    }

    fn contains(&self, point: Point) -> bool {
        todo!()
    }
}

/// The index of the shape a click at `point` lands on. Shapes later in the
/// list are drawn on top, so the last shape that contains the point wins.
pub fn clicked(shapes: &[Box<dyn Shape>], point: Point) -> Option<usize> {
    todo!()
}

/// How much area all the shapes cover together, counting overlaps twice.
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f32 {
    todo!()
}
