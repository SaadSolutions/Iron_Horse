//! The inventory screen.

use macroquad::color::Color;
use macroquad::math::{Rect, Vec2};
use macroquad::window::{screen_height, screen_width};

use crate::graphics::{self, Shape};

use super::{
    draw_panel, draw_text_top_left, line_height, BODY_SIZE, HIGHLIGHT_COLOR, MUTED_TEXT_COLOR,
    PADDING, SMALL_SIZE, TEXT_COLOR, TITLE_SIZE,
};

/// One row of the inventory, ready to display.
pub struct Entry<'a> {
    pub name: &'a str,
    pub description: &'a str,
    pub count: u32,
    pub shape: Shape,
    pub color: Color,
}

const WIDTH: f32 = 560.0;
const ROW_HEIGHT: f32 = 64.0;
const ICON_SIZE: f32 = 14.0;

pub fn draw(entries: &[Entry]) {
    let rows = entries.len().max(1) as f32;
    let height =
        PADDING * 3.0 + line_height(TITLE_SIZE) + rows * ROW_HEIGHT + line_height(SMALL_SIZE);
    let rect = Rect::new(
        (screen_width() - WIDTH) / 2.0,
        ((screen_height() - height) / 2.0).max(PADDING),
        WIDTH,
        height,
    );
    draw_panel(rect);

    let x = rect.x + PADDING;
    let mut y = rect.y + PADDING;
    draw_text_top_left("Inventory", x, y, TITLE_SIZE, HIGHLIGHT_COLOR);
    y += line_height(TITLE_SIZE);

    if entries.is_empty() {
        draw_text_top_left(
            "Your pockets are empty.",
            x,
            y + PADDING,
            BODY_SIZE,
            MUTED_TEXT_COLOR,
        );
    }
    for entry in entries {
        let icon_center = Vec2::new(x + ICON_SIZE * 1.5, y + ROW_HEIGHT / 2.0);
        graphics::draw_shape(icon_center, ICON_SIZE, entry.shape, entry.color);

        let text_x = x + ICON_SIZE * 4.0;
        let title = format!("{}  x{}", entry.name, entry.count);
        draw_text_top_left(&title, text_x, y + 8.0, BODY_SIZE, TEXT_COLOR);
        draw_text_top_left(
            entry.description,
            text_x,
            y + 8.0 + line_height(BODY_SIZE),
            SMALL_SIZE,
            MUTED_TEXT_COLOR,
        );
        y += ROW_HEIGHT;
    }

    let footer_y = rect.bottom() - PADDING - line_height(SMALL_SIZE);
    draw_text_top_left(
        "I / Esc to close",
        x,
        footer_y,
        SMALL_SIZE,
        MUTED_TEXT_COLOR,
    );
}
