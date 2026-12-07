//! Screen-space interface: everything drawn on top of the world.
//!
//! UI functions take plain data (strings, numbers) rather than game types,
//! so they stay simple and the game decides what to show.

pub mod dialogue_box;
pub mod hud;
pub mod inventory_panel;

use macroquad::color::Color;
use macroquad::math::Rect;
use macroquad::shapes::{draw_rectangle, draw_rectangle_lines};
use macroquad::text::{draw_text, measure_text};

pub const TEXT_COLOR: Color = Color::new(0.95, 0.93, 0.88, 1.0);
pub const MUTED_TEXT_COLOR: Color = Color::new(0.7, 0.68, 0.62, 1.0);
pub const HIGHLIGHT_COLOR: Color = Color::new(0.98, 0.8, 0.3, 1.0);
const PANEL_COLOR: Color = Color::new(0.08, 0.07, 0.06, 0.92);
const PANEL_BORDER_COLOR: Color = Color::new(0.6, 0.5, 0.35, 1.0);

pub const BODY_SIZE: f32 = 24.0;
pub const TITLE_SIZE: f32 = 28.0;
pub const SMALL_SIZE: f32 = 20.0;
/// Space between the edge of a panel and its contents.
pub const PADDING: f32 = 20.0;

/// A dark box with a border, used behind dialogue and menus.
pub fn draw_panel(rect: Rect) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, PANEL_COLOR);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 3.0, PANEL_BORDER_COLOR);
}

/// Draws text with its top-left corner at (`x`, `y`).
/// (macroquad positions text by its baseline, which is awkward for layout.)
pub fn draw_text_top_left(text: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text(text, x, y + size * 0.75, size, color);
}

pub fn text_width(text: &str, size: f32) -> f32 {
    measure_text(text, None, size as u16, 1.0).width
}

/// The height of one line of text, including spacing.
pub fn line_height(size: f32) -> f32 {
    size * 1.25
}

/// Splits `text` into lines no wider than `max_width`, breaking between words.
/// `measure` returns the width of a string (injected so this can be tested).
pub fn wrap_text(text: &str, max_width: f32, measure: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if measure(&candidate) <= max_width || line.is_empty() {
                line = candidate;
            } else {
                lines.push(std::mem::replace(&mut line, word.to_owned()));
            }
        }
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn char_count(text: &str) -> f32 {
        text.chars().count() as f32
    }

    #[test]
    fn wraps_between_words() {
        assert_eq!(
            wrap_text("the quick brown fox", 10.0, char_count),
            ["the quick", "brown fox"]
        );
    }

    #[test]
    fn keeps_long_words_whole_and_respects_newlines() {
        assert_eq!(
            wrap_text("extraordinarily\nhi", 5.0, char_count),
            ["extraordinarily", "hi"]
        );
    }
}
