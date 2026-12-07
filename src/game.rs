//! Top-level game state: owns every object and runs them each frame.
//!
//! To add something new (enemies, pickups, a camera...), give it its own
//! module with `update` and `draw` methods, store it here, and call those
//! methods from `Game::update` and `Game::draw`.

use macroquad::time::get_frame_time;
use macroquad::window::{screen_height, screen_width};

use crate::input::PlayerInput;
use crate::player::Player;
use crate::world::World;

pub struct Game {
    world: World,
    player: Player,
}

impl Game {
    pub fn new() -> Self {
        let world = World::new(screen_width(), screen_height());
        let player = Player::new(world.bounds.center());
        Self { world, player }
    }

    /// Advances the simulation by one frame.
    pub fn update(&mut self) {
        // Follow the window if the user resizes it.
        self.world = World::new(screen_width(), screen_height());

        let input = PlayerInput::read();
        let dt = get_frame_time();
        self.player.update(&input, dt, self.world.bounds);
    }

    /// Renders the current state. Draw order is back to front.
    pub fn draw(&self) {
        self.world.draw();
        self.player.draw();
    }
}
