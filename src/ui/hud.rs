//! Always-visible interface: name tags, prompts, messages and key hints.

use macroquad::color::Color;
use macroquad::math::{Rect, Vec2};
use macroquad::shapes::draw_rectangle;
use macroquad::window::screen_height;

use super::{
    draw_panel, draw_text_top_left, line_height, text_width, HIGHLIGHT_COLOR, MUTED_TEXT_COLOR,
    PADDING, SMALL_SIZE, TEXT_COLOR,
};

const TAG_BACKGROUND: Color = Color::new(0.0, 0.0, 0.0, 0.5);

/// A small label centered horizontally on `anchor` (a screen position), sitting above it.
pub fn draw_tag(anchor: Vec2, text: &str, color: Color) {
    let width = text_width(text, SMALL_SIZE) + 12.0;
    let height = line_height(SMALL_SIZE);
    let x = anchor.x - width / 2.0;
    let y = anchor.y - height;
    draw_rectangle(x, y, width, height, TAG_BACKGROUND);
    draw_text_top_left(text, x + 6.0, y + 2.0, SMALL_SIZE, color);
}

/// A character's name above their head.
pub fn draw_name(anchor: Vec2, name: &str) {
    draw_tag(anchor, name, TEXT_COLOR);
}

/// "[E] Talk" style prompt.
pub fn draw_prompt(anchor: Vec2, key: &str, action: &str) {
    draw_tag(anchor, &format!("[{key}] {action}"), HIGHLIGHT_COLOR);
}

/// Recent messages stacked in the top-left corner, fading out.
pub fn draw_notifications<'a>(messages: impl Iterator<Item = (&'a str, f32)>) {
    let mut y = PADDING;
    for (text, opacity) in messages {
        let color = Color {
            a: opacity,
            ..TEXT_COLOR
        };
        let width = text_width(text, SMALL_SIZE) + PADDING;
        draw_rectangle(
            PADDING,
            y,
            width,
            line_height(SMALL_SIZE) + 6.0,
            Color {
                a: 0.6 * opacity,
                ..TAG_BACKGROUND
            },
        );
        draw_text_top_left(text, PADDING + PADDING / 2.0, y + 4.0, SMALL_SIZE, color);
        y += line_height(SMALL_SIZE) + 10.0;
    }
}

/// Key hints along the bottom of the screen.
pub fn draw_controls(hint: &str) {
    let height = line_height(SMALL_SIZE) + 8.0;
    let rect = Rect::new(
        PADDING,
        screen_height() - height - 12.0,
        text_width(hint, SMALL_SIZE) + PADDING,
        height,
    );
    draw_panel(rect);
    draw_text_top_left(
        hint,
        rect.x + PADDING / 2.0,
        rect.y + 4.0,
        SMALL_SIZE,
        MUTED_TEXT_COLOR,
    );
}
