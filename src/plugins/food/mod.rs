use bevy::prelude::*;
use rand::Rng;

pub struct FoodPlugin;

use crate::core::*;

impl Plugin for FoodPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (initialize_food, spawn_food_when_consumed).chain());
    }
}

fn initialize_food(
    mut commands: Commands,
    grid: Res<GridSize>,
    snake_segments: Query<&GridPosition, With<SnakeSegment>>,
    mut rand: ResMut<RandomSource>,
    mut game_start: EventReader<GameStartEvent>,
) {
    if snake_segments.is_empty() {
        return;
    }

    if game_start.is_empty() {
        return;
    }

    game_start.clear();

    let occupied_cells: Vec<GridPosition> = snake_segments.iter().copied().collect();

    let mut food_position = GridPosition { x: 0, y: 0 };
    loop {
        let x: u32 = rand.rng.gen_range(0..grid.size.x);
        let y: u32 = rand.rng.gen_range(0..grid.size.y);
        if !occupied_cells.iter().any(|pos| pos.x == x && pos.y == y) {
            food_position.x = x;
            food_position.y = y;
            break;
        }
    }

    commands.spawn((
        food_position,
        Food,
        Sprite {
            color: FOOD_COLOR,
            custom_size: Some(Vec2::splat(grid.pixels as f32 - 6.0)),
            ..Default::default()
        },
        Transform::from_translation(grid.to_pixels(food_position, 1.0)),
    ));
}

fn spawn_food_when_consumed(
    mut commands: Commands,
    grid: Res<GridSize>,
    mut q: ParamSet<(
        Query<&GridPosition, With<SnakeSegment>>,
        Query<(Entity, &GridPosition), With<Food>>,
    )>,
    mut rand: ResMut<RandomSource>,
    mut food_consumed: EventReader<FoodConsumedEvent>,
) {
    //move the co-ordinate to a new position.
    if food_consumed.is_empty() {
        return;
    }

    food_consumed.clear();

    //clear old food entity
    let food_query = q.p1();
    let food_segments: Vec<_> = food_query.iter().collect();
    let food_item = food_segments.first().map(|(entity, _)| *entity);
    if let Some(food_entity) = food_item {
        commands.entity(food_entity).despawn_recursive();
    }

    //get occupied positions
    let seg_query = q.p0();
    let occupied_cells: Vec<GridPosition> = seg_query.iter().map(|s| *s).collect();

    // get new food position
    let mut food_position = GridPosition { x: 0, y: 0 };
    loop {
        let x: u32 = rand.rng.gen_range(0..grid.size.x);
        let y: u32 = rand.rng.gen_range(0..grid.size.y);
        if !occupied_cells.iter().any(|pos| pos.x == x && pos.y == y) {
            food_position.x = x;
            food_position.y = y;
            break;
        }
    }

    // spawn new food.
    commands.spawn((
        food_position,
        Food,
        Sprite {
            color: FOOD_COLOR,
            custom_size: Some(Vec2::splat(grid.pixels as f32 - 6.0)),
            ..Default::default()
        },
        Transform::from_translation(grid.to_pixels(food_position, 1.0)),
    ));
}