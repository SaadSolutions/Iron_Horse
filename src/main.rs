//! Iron Horse: entry point.
//!
//! This file only sets up the window and runs the main loop.
//! Game logic lives in `game.rs` and the modules it uses.

mod config;
mod game;
mod input;
mod player;
mod world;

use macroquad::window::{next_frame, Conf};

use crate::game::Game;

fn window_conf() -> Conf {
    Conf {
        window_title: config::WINDOW_TITLE.to_owned(),
        window_width: config::WINDOW_WIDTH,
        window_height: config::WINDOW_HEIGHT,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();
    loop {
        game.update();
        game.draw();
        next_frame().await;
    }
}
