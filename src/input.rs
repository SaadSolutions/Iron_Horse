//! Translates raw keyboard state into game actions.
//!
//! The rest of the game never asks "is W pressed?", only "does the player
//! want to move up?". Rebinding keys or adding gamepad support only
//! touches this file.

use macroquad::input::{is_key_down, is_key_pressed, KeyCode};
use macroquad::math::Vec2;

const UP_KEYS: &[KeyCode] = &[KeyCode::W, KeyCode::Up];
const DOWN_KEYS: &[KeyCode] = &[KeyCode::S, KeyCode::Down];
const LEFT_KEYS: &[KeyCode] = &[KeyCode::A, KeyCode::Left];
const RIGHT_KEYS: &[KeyCode] = &[KeyCode::D, KeyCode::Right];
const INTERACT_KEYS: &[KeyCode] = &[KeyCode::E, KeyCode::Space, KeyCode::Enter];
const INVENTORY_KEYS: &[KeyCode] = &[KeyCode::I, KeyCode::Tab];
const CANCEL_KEYS: &[KeyCode] = &[KeyCode::Escape];
const SAVE_KEYS: &[KeyCode] = &[KeyCode::F5];
const LOAD_KEYS: &[KeyCode] = &[KeyCode::F9];
/// Number keys pick dialogue choices: the first key picks choice 0, etc.
const CHOICE_KEYS: &[KeyCode] = &[
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
    KeyCode::Key6,
    KeyCode::Key7,
    KeyCode::Key8,
    KeyCode::Key9,
];

/// Human-readable key hints, shown in the interface.
pub const CONTROLS_HINT: &str = "WASD move   E talk   I inventory   F5 save   F9 load";
pub const INTERACT_HINT: &str = "E";

/// Everything the player is asking the game to do this frame.
///
/// Fields other than `movement` are true only on the frame the key goes down.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Actions {
    /// Desired movement direction. Length is 0 (no movement) or 1.
    pub movement: Vec2,
    pub interact: bool,
    pub toggle_inventory: bool,
    pub cancel: bool,
    /// A dialogue choice picked with a number key (0-based).
    pub choice: Option<usize>,
    pub save: bool,
    pub load: bool,
}

impl Actions {
    /// Reads the current keyboard state.
    pub fn read() -> Self {
        Self {
            movement: movement_direction(
                any_down(UP_KEYS),
                any_down(DOWN_KEYS),
                any_down(LEFT_KEYS),
                any_down(RIGHT_KEYS),
            ),
            interact: any_pressed(INTERACT_KEYS),
            toggle_inventory: any_pressed(INVENTORY_KEYS),
            cancel: any_pressed(CANCEL_KEYS),
            choice: CHOICE_KEYS.iter().position(|&key| is_key_pressed(key)),
            save: any_pressed(SAVE_KEYS),
            load: any_pressed(LOAD_KEYS),
        }
    }
}

fn any_down(keys: &[KeyCode]) -> bool {
    keys.iter().any(|&key| is_key_down(key))
}

fn any_pressed(keys: &[KeyCode]) -> bool {
    keys.iter().any(|&key| is_key_pressed(key))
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
