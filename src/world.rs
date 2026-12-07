//! The 2D plane the game takes place on.

use macroquad::math::Rect;
use macroquad::shapes::draw_line;
use macroquad::window::clear_background;

use crate::config::{BACKGROUND_COLOR, GRID_COLOR, GRID_LINE_THICKNESS, GRID_SPACING};

/// The playable area. Everything in the game lives inside `bounds`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct World {
    pub bounds: Rect,
}

impl World {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            bounds: Rect::new(0.0, 0.0, width, height),
        }
    }

    /// Draws the background and a grid so movement is easy to see.
    pub fn draw(&self) {
        clear_background(BACKGROUND_COLOR);

        let Rect { x, y, w, h } = self.bounds;
        for line_x in grid_lines(x, x + w) {
            draw_line(line_x, y, line_x, y + h, GRID_LINE_THICKNESS, GRID_COLOR);
        }
        for line_y in grid_lines(y, y + h) {
            draw_line(x, line_y, x + w, line_y, GRID_LINE_THICKNESS, GRID_COLOR);
        }
    }
}

/// Positions of grid lines between `start` and `end`, `GRID_SPACING` apart.
fn grid_lines(start: f32, end: f32) -> impl Iterator<Item = f32> {
    (0..)
        .map(move |i| start + i as f32 * GRID_SPACING)
        .take_while(move |&pos| pos <= end)
}
