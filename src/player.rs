//! The player-controlled character.

use macroquad::math::{Rect, Vec2};

use crate::config::{PLAYER_COLOR, PLAYER_RADIUS, PLAYER_SPEED};
use crate::geometry::Circle;
use crate::graphics;

#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub position: Vec2,
    /// The direction the player last moved in (drawn as where they look).
    pub facing: Vec2,
    pub radius: f32,
    /// Movement speed in pixels per second.
    pub speed: f32,
}

impl Player {
    pub fn new(position: Vec2) -> Self {
        Self {
            position,
            facing: Vec2::Y,
            radius: PLAYER_RADIUS,
            speed: PLAYER_SPEED,
        }
    }

    pub fn collider(&self) -> Circle {
        Circle::new(self.position, self.radius)
    }

    /// Moves the player for one frame.
    ///
    /// - `movement`: desired direction (length 0 or 1).
    /// - `dt`: frame time in seconds, so speed does not depend on frame rate.
    /// - `obstacles`: solid circles the player cannot walk through.
    /// - `bounds`: area the whole player must stay inside.
    pub fn update(&mut self, movement: Vec2, dt: f32, obstacles: &[Circle], bounds: Rect) {
        if movement != Vec2::ZERO {
            self.facing = movement;
        }
        self.position += movement * self.speed * dt;
        for obstacle in obstacles {
            self.push_out_of(obstacle);
        }
        self.keep_inside(bounds);
    }

    pub fn draw(&self) {
        graphics::draw_character(self.position, self.radius, PLAYER_COLOR, self.facing);
    }

    /// If overlapping `obstacle`, moves the player to just touch its edge.
    fn push_out_of(&mut self, obstacle: &Circle) {
        let offset = self.position - obstacle.center;
        let min_distance = self.radius + obstacle.radius;
        if offset.length() < min_distance {
            // When exactly on top of the obstacle any direction will do.
            let direction = offset.try_normalize().unwrap_or(Vec2::Y);
            self.position = obstacle.center + direction * min_distance;
        }
    }

    /// Clamps the position so the player's edge never leaves `bounds`.
    fn keep_inside(&mut self, bounds: Rect) {
        let min = Vec2::new(bounds.left(), bounds.top()) + self.radius;
        let max = Vec2::new(bounds.right(), bounds.bottom()) - self.radius;
        // If the bounds are smaller than the player, max < min; `max(min)` avoids a panic.
        self.position = self.position.clamp(min, max.max(min));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOUNDS: Rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 800.0,
        h: 600.0,
    };

    #[test]
    fn moves_by_speed_times_dt_and_faces_that_way() {
        let mut player = Player::new(Vec2::new(400.0, 300.0));
        player.speed = 100.0;
        player.update(Vec2::X, 0.5, &[], BOUNDS);
        assert_eq!(player.position, Vec2::new(450.0, 300.0));
        assert_eq!(player.facing, Vec2::X);
    }

    #[test]
    fn stays_still_without_input() {
        let start = Vec2::new(400.0, 300.0);
        let mut player = Player::new(start);
        player.update(Vec2::ZERO, 1.0, &[], BOUNDS);
        assert_eq!(player.position, start);
    }

    #[test]
    fn cannot_leave_the_bounds() {
        let mut player = Player::new(Vec2::new(400.0, 300.0));
        player.update(Vec2::NEG_X, 100.0, &[], BOUNDS);
        assert_eq!(player.position.x, player.radius);

        player.update(Vec2::Y, 100.0, &[], BOUNDS);
        assert_eq!(player.position.y, BOUNDS.h - player.radius);
    }

    #[test]
    fn cannot_walk_through_obstacles() {
        let mut player = Player::new(Vec2::new(100.0, 300.0));
        let rock = Circle::new(Vec2::new(200.0, 300.0), 30.0);
        player.update(Vec2::X, 10.0, &[rock], BOUNDS);
        // Ends up on the far side or touching; never overlapping.
        assert!(player.collider().gap_to(&rock) >= -0.001);
    }
}
