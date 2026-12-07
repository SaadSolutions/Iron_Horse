//! Small shape helpers shared by collision and interaction code.

use macroquad::math::Vec2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    pub center: Vec2,
    pub radius: f32,
}

impl Circle {
    pub fn new(center: Vec2, radius: f32) -> Self {
        Self { center, radius }
    }

    pub fn overlaps(&self, other: &Circle) -> bool {
        self.center.distance(other.center) < self.radius + other.radius
    }

    /// Distance between the two circles' edges (negative when overlapping).
    pub fn gap_to(&self, other: &Circle) -> f32 {
        self.center.distance(other.center) - self.radius - other.radius
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlap_and_gap() {
        let a = Circle::new(Vec2::ZERO, 10.0);
        let b = Circle::new(Vec2::new(25.0, 0.0), 10.0);
        assert!(!a.overlaps(&b));
        assert_eq!(a.gap_to(&b), 5.0);

        let c = Circle::new(Vec2::new(15.0, 0.0), 10.0);
        assert!(a.overlaps(&c));
    }
}
