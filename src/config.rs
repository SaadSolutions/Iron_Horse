//! Tunable values for the game, kept in one place so they are easy to find and change.

use macroquad::color::{Color, DARKGRAY, GOLD};

/// Window settings.
pub const WINDOW_TITLE: &str = "Iron Horse";
pub const WINDOW_WIDTH: i32 = 1280;
pub const WINDOW_HEIGHT: i32 = 720;

/// The plane (the background the player moves across).
pub const BACKGROUND_COLOR: Color = Color::new(0.08, 0.09, 0.11, 1.0);
pub const GRID_COLOR: Color = DARKGRAY;
pub const GRID_SPACING: f32 = 64.0;
pub const GRID_LINE_THICKNESS: f32 = 1.0;

/// The player circle.
pub const PLAYER_RADIUS: f32 = 24.0;
/// Movement speed in pixels per second.
pub const PLAYER_SPEED: f32 = 320.0;
pub const PLAYER_COLOR: Color = GOLD;
