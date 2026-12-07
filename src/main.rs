//! Iron Horse: entry point.
//!
//! This file only loads the content, sets up the window and runs the main
//! loop. Game logic lives in `game.rs` and the modules it uses.

mod camera;
mod config;
mod content;
mod dialogue;
mod game;
mod geometry;
mod graphics;
mod ids;
mod input;
mod inventory;
mod item;
mod notifications;
mod npc;
mod player;
mod progress;
mod save;
mod ui;
mod world;

use macroquad::window::{next_frame, Conf};

use crate::content::Content;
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
    let content = match Content::load() {
        Ok(content) => content,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    };

    let mut game = Game::new(content);
    loop {
        game.update();
        game.draw();
        next_frame().await;
    }
}
