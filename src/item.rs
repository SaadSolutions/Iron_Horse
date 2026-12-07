//! Items: their definitions and the copies lying around the world.

use macroquad::math::Vec2;
use serde::Deserialize;

use crate::config::ITEM_SIZE;
use crate::geometry::Circle;
use crate::graphics::{self, Rgb, Shape};
use crate::ids::{ItemId, PlacementId};

/// What a kind of item is. Loaded from `assets/items.ron`.
#[derive(Debug, Clone, Deserialize)]
pub struct ItemDef {
    pub name: String,
    pub description: String,
    pub shape: Shape,
    pub color: Rgb,
}

impl ItemDef {
    pub fn draw(&self, center: Vec2, size: f32, time: f32) {
        graphics::draw_item(center, size, self.shape, self.color.into(), time);
    }
}

/// One item lying in the world, waiting to be picked up.
#[derive(Debug, Clone, Deserialize)]
pub struct ItemPlacement {
    pub id: PlacementId,
    pub item: ItemId,
    pub position: Vec2,
}

impl ItemPlacement {
    pub fn collider(&self) -> Circle {
        Circle::new(self.position, ITEM_SIZE)
    }
}
