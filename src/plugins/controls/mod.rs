use bevy::prelude::*;

use crate::core::*;
pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (update_direction_on_keypress, other_keys));
    }
}

fn update_direction_on_keypress(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut snake_head: ResMut<SnakeHead>,
) {
    let keys = [
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
        KeyCode::ArrowRight,
        KeyCode::ArrowLeft,
    ];

    for key in keys.iter().filter(|k| keyboard.just_pressed(**k)) {
        if let Some(direction) = Direction::from_key(&key) {
            if !snake_head.direction.is_opposite(&direction) {
                snake_head.direction = direction;
            }
        }
    }
}

fn other_keys(keyboard: Res<ButtonInput<KeyCode>>, mut game_state: ResMut<GameState>) {
    //pause
    //resume
    //reset

    if keyboard.just_pressed(KeyCode::KeyP) {
        game_state.state = match game_state.state {
            Status::Running => Status::Paused,
            Status::Paused => Status::Running,
            Status::End => Status::End,
        }
    }
}