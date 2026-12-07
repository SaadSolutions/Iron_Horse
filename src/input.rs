//! Translates raw keyboard state into game intentions.
//!
//! Keeping input handling here means the rest of the game never asks
//! "is W pressed?", only "which way does the player want to move?".
//! Adding gamepad support or rebinding keys only touches this file.

use macroquad::input::{is_key_down, KeyCode};
use macroquad::math::Vec2;

const UP_KEYS: &[KeyCode] = &[KeyCode::W, KeyCode::Up];
const DOWN_KEYS: &[KeyCode] = &[KeyCode::S, KeyCode::Down];
const LEFT_KEYS: &[KeyCode] = &[KeyCode::A, KeyCode::Left];
const RIGHT_KEYS: &[KeyCode] = &[KeyCode::D, KeyCode::Right];

/// Everything the player is asking the game to do this frame.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct PlayerInput {
    /// Desired movement direction. Length is 0 (no movement) or 1.
    pub movement: Vec2,
}

impl PlayerInput {
    /// Reads the current keyboard state.
    pub fn read() -> Self {
        Self {
            movement: movement_direction(
                any_down(UP_KEYS),
                any_down(DOWN_KEYS),
                any_down(LEFT_KEYS),
                any_down(RIGHT_KEYS),
            ),
        }
    }
}

fn any_down(keys: &[KeyCode]) -> bool {
    keys.iter().any(|&key| is_key_down(key))
}

/// Combines directional buttons into a unit vector (or zero).
///
/// Screen coordinates grow downwards, so "up" is negative y.
/// The result is normalized so moving diagonally is not faster
/// than moving in a straight line.
fn movement_direction(up: bool, down: bool, left: bool, right: bool) -> Vec2 {
    let axis = |negative: bool, positive: bool| positive as i8 as f32 - negative as i8 as f32;
    Vec2::new(axis(left, right), axis(up, down)).normalize_or_zero()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_keys_means_no_movement() {
        assert_eq!(movement_direction(false, false, false, false), Vec2::ZERO);
    }

    #[test]
    fn opposite_keys_cancel_out() {
        assert_eq!(movement_direction(true, true, true, true), Vec2::ZERO);
    }

    #[test]
    fn up_is_negative_y() {
        assert_eq!(
            movement_direction(true, false, false, false),
            Vec2::new(0.0, -1.0)
        );
    }

    #[test]
    fn diagonal_movement_is_normalized() {
        let direction = movement_direction(false, true, false, true);
        assert!((direction.length() - 1.0).abs() < 1e-6);
        assert!(direction.x > 0.0 && direction.y > 0.0);
    }
}
