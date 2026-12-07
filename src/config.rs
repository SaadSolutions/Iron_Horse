//! Tunable values for the game, kept in one place so they are easy to find and change.
//!
//! Content (characters, items, dialogue, map layout) lives in `assets/` instead.

use macroquad::color::Color;

// Window
pub const WINDOW_TITLE: &str = "Iron Horse";
pub const WINDOW_WIDTH: i32 = 1280;
pub const WINDOW_HEIGHT: i32 = 720;

// World
/// Color shown outside the edges of the world.
pub const VOID_COLOR: Color = Color::new(0.06, 0.07, 0.09, 1.0);
pub const GROUND_COLOR: Color = Color::new(0.27, 0.45, 0.25, 1.0);
pub const GRID_COLOR: Color = Color::new(0.23, 0.40, 0.21, 1.0);
pub const WORLD_EDGE_COLOR: Color = Color::new(0.18, 0.15, 0.12, 1.0);
pub const GRID_SPACING: f32 = 64.0;
pub const GRID_LINE_THICKNESS: f32 = 2.0;

// Player
pub const PLAYER_RADIUS: f32 = 22.0;
/// Movement speed in pixels per second.
pub const PLAYER_SPEED: f32 = 320.0;
pub const PLAYER_COLOR: Color = Color::new(0.95, 0.78, 0.25, 1.0);

// Characters and items
pub const NPC_RADIUS: f32 = 24.0;
/// How close (edge to edge, in pixels) the player must be to talk to someone.
pub const INTERACT_RANGE: f32 = 40.0;
/// Size of an item's placeholder graphic, and its pickup radius.
pub const ITEM_SIZE: f32 = 12.0;

// Saving
/// Written to the directory the game is started from.
pub const SAVE_FILE: &str = "savegame.ron";

// Interface
/// How long on-screen messages ("Picked up Apple") stay visible, in seconds.
pub const NOTIFICATION_DURATION: f32 = 3.0;
