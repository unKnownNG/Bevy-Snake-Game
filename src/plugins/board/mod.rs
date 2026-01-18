use bevy::prelude::*;
use bevy::text::FontSmoothing;

use crate::core::*;
pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (draw_canvas, add_instructions).chain());
    }
}

fn draw_canvas(grid: Res<GridSize>, mut commands: Commands) {
    //background
    let background_size = BOARD_SIZE;
    commands.spawn((
        Sprite {
            color: BACKGROUND_COLOR,
            custom_size: Some(background_size),
            ..Default::default()
        },
        Transform::from_xyz(0.0, 0.0, -2.0),
    ));

    //canvas
    let board_size = Vec2::new(
        grid.size.x as f32 * grid.pixels as f32,
        grid.size.y as f32 * grid.pixels as f32,
    );

    commands.spawn((
        Sprite {
            color: CANVAS_COLOR,
            custom_size: Some(board_size),
            ..Default::default()
        },
        Transform::from_xyz(0.0, 0.0, -1.0),
    ));
    //temporary plot grids
    // for x in 0..=grid.size.x {
    //     for y in 0..=grid.size.y {
    //         let position = GridPosition { x: x, y: y };
    //         commands.spawn((
    //             Sprite {
    //                 color: Color::srgb(210.0 / 255.0, 210.0 / 255.0, 210.0 / 255.0),
    //                 custom_size: Some(Vec2::splat(grid.pixels as f32 - 1_f32)),
    //                 ..Default::default()
    //             },
    //             Transform::from_translation(grid.to_pixels(position, 1.0)),
    //         ));
    //     }
    // }
}

fn add_instructions(mut commands: Commands, grid: Res<GridSize>, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/BebasNeue-Regular.ttf");

    let offset: Vec3 = grid.to_pixels(
        GridPosition {
            x: 0,
            y: (grid.size.y / 2) as u32,
        },
        1.0,
    ) + Vec3::new(-200.0, 0.0, 0.0);
    let text_style = TextFont {
        font: font.clone(),
        font_size: 24.0,
        font_smoothing: FontSmoothing::None,
        ..Default::default()
    };
    let text_instructions = "INSTRUCTIONS\n\n\n\n\n\nLeft/Right/Top/Bottom\nArrows Keys to move\n\n\nPress P to (un)pause\n\n\nR to reset";

    commands.spawn((
        Text2d::new(text_instructions),
        text_style,
        TextLayout::new_with_justify(JustifyText::Center),
        TextColor(DEFAULT_TEXT_COLOR),
        Transform::from_translation(offset),
    ));
}