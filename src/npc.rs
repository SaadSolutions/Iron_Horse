//! Non-player characters the player can talk to.

use macroquad::math::Vec2;
use serde::Deserialize;

use crate::config::{INTERACT_RANGE, NPC_RADIUS};
use crate::geometry::Circle;
use crate::graphics::{self, Rgb};
use crate::ids::{DialogueId, NpcId};

/// Loaded from the `npcs` list in `assets/world.ron`.
#[derive(Debug, Clone, Deserialize)]
pub struct Npc {
    pub id: NpcId,
    pub name: String,
    pub position: Vec2,
    pub color: Rgb,
    pub dialogue: DialogueId,
}

impl Npc {
    pub fn collider(&self) -> Circle {
        Circle::new(self.position, NPC_RADIUS)
    }

    /// Draws the NPC looking towards `look_at`.
    pub fn draw(&self, look_at: Vec2) {
        let facing = look_at - self.position;
        graphics::draw_character(self.position, NPC_RADIUS, self.color.into(), facing);
    }
}

/// The closest NPC near enough for `player` to talk to, if any.
pub fn nearest_in_reach<'a>(npcs: &'a [Npc], player: &Circle) -> Option<&'a Npc> {
    npcs.iter()
        .map(|npc| (npc, npc.collider().gap_to(player)))
        .filter(|&(_, gap)| gap <= INTERACT_RANGE)
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(npc, _)| npc)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn npc(id: &str, x: f32) -> Npc {
        Npc {
            id: id.into(),
            name: id.to_owned(),
            position: Vec2::new(x, 0.0),
            color: Rgb(1.0, 1.0, 1.0),
            dialogue: "any".into(),
        }
    }

    #[test]
    fn picks_the_closest_npc_in_range() {
        let npcs = [npc("far", 1000.0), npc("near", 60.0), npc("nearer", -50.0)];
        let player = Circle::new(Vec2::ZERO, 10.0);
        assert_eq!(nearest_in_reach(&npcs, &player).unwrap().name, "nearer");
    }

    #[test]
    fn nobody_in_range() {
        let npcs = [npc("far", 1000.0)];
        let player = Circle::new(Vec2::ZERO, 10.0);
        assert!(nearest_in_reach(&npcs, &player).is_none());
    }
}
