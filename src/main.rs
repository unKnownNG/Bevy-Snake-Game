#![allow(unused)]
use bevy::prelude::*;
use dotenvy::dotenv;

mod core;
mod plugins;

use core::*;
use plugins::*;

fn main() {
    dotenv().ok();
    let game_title = std::env::var("GAME_TITLE").unwrap_or_else(|_| "My Snake Game".to_string());
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: game_title.into(),
                resolution: BOARD_SIZE.into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            SharedPlugin,
            ControlsPlugin,
            CameraPlugin,
            BoardPlugin,
            GamePlugin,
            SnakePlugin,
            FoodPlugin,
            ScorePlugin,
        ))
        .run();

    info!("Bevy app is running!");
}