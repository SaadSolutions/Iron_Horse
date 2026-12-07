//! Decides which part of the world is visible on screen.

use macroquad::camera::Camera2D;
use macroquad::math::{Rect, Vec2};

/// The world-space rectangle to show: centered on `target`, but never
/// showing past the world's edges. If the world is smaller than the view
/// along an axis, the world is centered along that axis instead.
pub fn view_rect(target: Vec2, view_size: Vec2, world_size: Vec2) -> Rect {
    let axis = |target: f32, view: f32, world: f32| {
        if world <= view {
            (world - view) / 2.0
        } else {
            (target - view / 2.0).clamp(0.0, world - view)
        }
    };
    Rect::new(
        axis(target.x, view_size.x, world_size.x),
        axis(target.y, view_size.y, world_size.y),
        view_size.x,
        view_size.y,
    )
}

/// A macroquad camera that shows exactly `view` (one world pixel per screen pixel).
pub fn camera_for(view: Rect) -> Camera2D {
    let mut camera = Camera2D::from_display_rect(view);
    // `from_display_rect` assumes y points up; our world has y pointing down.
    camera.zoom.y = -camera.zoom.y;
    camera
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: Vec2 = Vec2::new(800.0, 600.0);
    const WORLD: Vec2 = Vec2::new(2000.0, 1500.0);

    #[test]
    fn centers_on_target() {
        let view = view_rect(Vec2::new(1000.0, 700.0), VIEW, WORLD);
        assert_eq!(view.center(), Vec2::new(1000.0, 700.0));
    }

    #[test]
    fn stops_at_world_edges() {
        let view = view_rect(Vec2::new(10.0, 1490.0), VIEW, WORLD);
        assert_eq!((view.x, view.bottom()), (0.0, WORLD.y));
    }

    #[test]
    fn centers_a_small_world() {
        let view = view_rect(Vec2::new(10.0, 10.0), VIEW, Vec2::new(400.0, 300.0));
        assert_eq!(view.center(), Vec2::new(200.0, 150.0));
    }
}
