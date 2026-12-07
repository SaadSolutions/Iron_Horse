//! Placeholder graphics: everything is drawn from simple shapes.
//!
//! All "what does X look like" code lives here, so replacing the
//! placeholders with real sprites later means changing only this file.

use macroquad::color::{Color, BLACK, WHITE};
use macroquad::math::Vec2;
use macroquad::shapes::{draw_circle, draw_circle_lines, draw_ellipse, draw_poly, draw_poly_lines};
use serde::Deserialize;

/// The outline shape used to draw an item.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum Shape {
    Circle,
    Square,
    Diamond,
    Triangle,
}

/// A color as written in content files: `(red, green, blue)`, each 0.0–1.0.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Rgb(pub f32, pub f32, pub f32);

impl From<Rgb> for Color {
    fn from(Rgb(r, g, b): Rgb) -> Self {
        Color::new(r, g, b, 1.0)
    }
}

const SHADOW: Color = Color::new(0.0, 0.0, 0.0, 0.25);
const OUTLINE_THICKNESS: f32 = 2.0;

/// Draws a person: a shadow, a round body with an outline, and two eyes
/// looking in `facing` direction.
pub fn draw_character(center: Vec2, radius: f32, color: Color, facing: Vec2) {
    draw_shadow(center, radius);
    draw_circle(center.x, center.y, radius, color);
    draw_circle_lines(
        center.x,
        center.y,
        radius,
        OUTLINE_THICKNESS,
        darken(color, 0.5),
    );

    let facing = facing.normalize_or(Vec2::Y);
    let side = facing.perp() * radius * 0.35;
    let forward = facing * radius * 0.4;
    for eye in [center + forward + side, center + forward - side] {
        draw_circle(eye.x, eye.y, radius * 0.2, WHITE);
        let pupil = eye + facing * radius * 0.07;
        draw_circle(pupil.x, pupil.y, radius * 0.1, BLACK);
    }
}

/// Draws a pickup, gently bobbing up and down over time.
pub fn draw_item(center: Vec2, size: f32, shape: Shape, color: Color, time: f32) {
    draw_shadow(center, size * 0.8);
    let bob = (time * 3.0 + center.x * 0.05).sin() * size * 0.25;
    draw_shape(
        center - Vec2::new(0.0, size * 0.4 + bob),
        size,
        shape,
        color,
    );
}

/// Draws `shape` filled with `color` and outlined in a darker shade.
pub fn draw_shape(center: Vec2, size: f32, shape: Shape, color: Color) {
    let outline = darken(color, 0.5);
    // Regular polygons: (number of sides, rotation in degrees).
    let polygon = match shape {
        Shape::Circle => {
            draw_circle(center.x, center.y, size, color);
            draw_circle_lines(center.x, center.y, size, OUTLINE_THICKNESS, outline);
            return;
        }
        Shape::Square => (4, 45.0),
        Shape::Diamond => (4, 0.0),
        Shape::Triangle => (3, -90.0),
    };
    let (sides, rotation) = polygon;
    draw_poly(center.x, center.y, sides, size, rotation, color);
    draw_poly_lines(
        center.x,
        center.y,
        sides,
        size,
        rotation,
        OUTLINE_THICKNESS,
        outline,
    );
}

fn draw_shadow(center: Vec2, radius: f32) {
    draw_ellipse(
        center.x,
        center.y + radius * 0.85,
        radius,
        radius * 0.35,
        0.0,
        SHADOW,
    );
}

/// Scales a color towards black; `amount` 0.0 keeps it, 1.0 makes it black.
pub fn darken(color: Color, amount: f32) -> Color {
    let keep = 1.0 - amount;
    Color::new(color.r * keep, color.g * keep, color.b * keep, color.a)
}
