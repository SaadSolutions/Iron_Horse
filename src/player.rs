//! The player-controlled circle.

use macroquad::math::{Rect, Vec2};
use macroquad::shapes::draw_circle;

use crate::config::{PLAYER_COLOR, PLAYER_RADIUS, PLAYER_SPEED};
use crate::input::PlayerInput;

#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub position: Vec2,
    pub radius: f32,
    /// Movement speed in pixels per second.
    pub speed: f32,
}

impl Player {
    pub fn new(position: Vec2) -> Self {
        Self {
            position,
            radius: PLAYER_RADIUS,
            speed: PLAYER_SPEED,
        }
    }

    /// Advances the player by one frame.
    ///
    /// `dt` is the frame time in seconds, so movement speed does not depend
    /// on frame rate. `bounds` is the area the whole circle must stay inside.
    pub fn update(&mut self, input: &PlayerInput, dt: f32, bounds: Rect) {
        self.position += input.movement * self.speed * dt;
        self.keep_inside(bounds);
    }

    pub fn draw(&self) {
        draw_circle(self.position.x, self.position.y, self.radius, PLAYER_COLOR);
    }

    /// Clamps the position so the circle's edge never leaves `bounds`.
    fn keep_inside(&mut self, bounds: Rect) {
        let min = Vec2::new(bounds.left(), bounds.top()) + self.radius;
        let max = Vec2::new(bounds.right(), bounds.bottom()) - self.radius;
        // If the bounds are smaller than the circle, max < min; `max(min)` avoids a panic.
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

    fn input(movement: Vec2) -> PlayerInput {
        PlayerInput { movement }
    }

    #[test]
    fn moves_by_speed_times_dt() {
        let mut player = Player::new(Vec2::new(400.0, 300.0));
        player.speed = 100.0;
        player.update(&input(Vec2::X), 0.5, BOUNDS);
        assert_eq!(player.position, Vec2::new(450.0, 300.0));
    }

    #[test]
    fn stays_still_without_input() {
        let start = Vec2::new(400.0, 300.0);
        let mut player = Player::new(start);
        player.update(&PlayerInput::default(), 1.0, BOUNDS);
        assert_eq!(player.position, start);
    }

    #[test]
    fn cannot_leave_the_bounds() {
        let mut player = Player::new(Vec2::new(400.0, 300.0));
        player.update(&input(Vec2::NEG_X), 100.0, BOUNDS);
        assert_eq!(player.position.x, player.radius);

        player.update(&input(Vec2::Y), 100.0, BOUNDS);
        assert_eq!(player.position.y, BOUNDS.h - player.radius);
    }
}
