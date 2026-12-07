//! The 2D plane the game takes place on, and what is placed on it.

use macroquad::math::{Rect, Vec2};
use macroquad::shapes::{draw_line, draw_rectangle, draw_rectangle_lines};
use serde::Deserialize;

use crate::config::{
    GRID_COLOR, GRID_LINE_THICKNESS, GRID_SPACING, GROUND_COLOR, WORLD_EDGE_COLOR,
};
use crate::item::ItemPlacement;
use crate::npc::Npc;

/// Loaded from `assets/world.ron`.
#[derive(Debug, Clone, Deserialize)]
pub struct World {
    pub size: Vec2,
    pub player_start: Vec2,
    pub npcs: Vec<Npc>,
    pub items: Vec<ItemPlacement>,
}

impl World {
    pub fn bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.x, self.size.y)
    }

    /// Draws the ground with a grid so movement is easy to see.
    pub fn draw_ground(&self) {
        let Rect { x, y, w, h } = self.bounds();
        draw_rectangle(x, y, w, h, GROUND_COLOR);
        for line_x in grid_lines(x, x + w) {
            draw_line(line_x, y, line_x, y + h, GRID_LINE_THICKNESS, GRID_COLOR);
        }
        for line_y in grid_lines(y, y + h) {
            draw_line(x, line_y, x + w, line_y, GRID_LINE_THICKNESS, GRID_COLOR);
        }
        draw_rectangle_lines(x, y, w, h, 6.0, WORLD_EDGE_COLOR);
    }
}

/// Positions of grid lines between `start` and `end`, `GRID_SPACING` apart.
fn grid_lines(start: f32, end: f32) -> impl Iterator<Item = f32> {
    (0..)
        .map(move |i| start + i as f32 * GRID_SPACING)
        .take_while(move |&pos| pos <= end)
}
