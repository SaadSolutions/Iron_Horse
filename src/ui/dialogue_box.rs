//! The conversation box at the bottom of the screen.

use macroquad::math::Rect;
use macroquad::window::{screen_height, screen_width};

use super::{
    draw_panel, draw_text_top_left, line_height, text_width, wrap_text, BODY_SIZE, HIGHLIGHT_COLOR,
    MUTED_TEXT_COLOR, PADDING, TEXT_COLOR, TITLE_SIZE,
};

const MAX_WIDTH: f32 = 900.0;
const MARGIN: f32 = 24.0;

/// Draws who is speaking, what they say, and the numbered choices.
pub fn draw(speaker: &str, text: &str, choices: &[&str]) {
    let width = (screen_width() - MARGIN * 2.0).min(MAX_WIDTH);
    let text_width_limit = width - PADDING * 2.0;
    let lines = wrap_text(text, text_width_limit, |s| text_width(s, BODY_SIZE));
    let choice_lines: Vec<String> = choices
        .iter()
        .enumerate()
        .map(|(i, choice)| format!("{}. {choice}", i + 1))
        .collect();

    let height = PADDING * 2.0
        + line_height(TITLE_SIZE)
        + line_height(BODY_SIZE) * (lines.len() + choice_lines.len()) as f32
        + PADDING;
    let rect = Rect::new(
        (screen_width() - width) / 2.0,
        screen_height() - height - MARGIN,
        width,
        height,
    );
    draw_panel(rect);

    let x = rect.x + PADDING;
    let mut y = rect.y + PADDING;
    draw_text_top_left(speaker, x, y, TITLE_SIZE, HIGHLIGHT_COLOR);
    y += line_height(TITLE_SIZE);
    for line in &lines {
        draw_text_top_left(line, x, y, BODY_SIZE, TEXT_COLOR);
        y += line_height(BODY_SIZE);
    }
    y += PADDING;
    for line in &choice_lines {
        draw_text_top_left(line, x, y, BODY_SIZE, MUTED_TEXT_COLOR);
        y += line_height(BODY_SIZE);
    }
}
