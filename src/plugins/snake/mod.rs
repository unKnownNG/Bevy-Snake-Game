use bevy::prelude::*;
mod helpers;

pub struct SnakePlugin;

use crate::core::*;
use helpers::wrap_counter;

impl Plugin for SnakePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (initialize_snake, move_snake));
    }
}

fn initialize_snake(
    mut commands: Commands,
    grid: Res<GridSize>,
    mut game_start: EventReader<GameStartEvent>,
) {
    if game_start.is_empty() {
        return;
    }

    game_start.clear();

    let center = GridPosition {
        x: (grid.size.x / 2) as u32,
        y: (grid.size.y / 2) as u32,
    };

    for snake_index in 0..=2 {
        let position = GridPosition {
            x: (center.x - snake_index) as u32,
            y: center.y as u32,
        };

        commands.spawn((
            position,
            SnakeSegment { index: snake_index },
            Sprite {
                color: SNAKE_COLOR,
                custom_size: Some(Vec2::splat(grid.pixels as f32 - SNAKE_CELL_PADDING)),
                ..Default::default()
            },
            Transform::from_translation(grid.to_pixels(position, 1.0)),
        ));
    }
}

fn move_snake(
    mut commands: Commands,
    snake_head: Res<SnakeHead>,
    grid: Res<GridSize>,
    mut q: ParamSet<(
        Query<(Entity, &GridPosition, &mut SnakeSegment), With<SnakeSegment>>,
        Query<(Entity, &GridPosition), With<Food>>,
    )>,
    mut propel_snake: EventReader<PropelSnakeEvent>,
    mut food_consume: EventWriter<FoodConsumedEvent>,
    mut increase_score: EventWriter<IncreaseScoreEvent>,
    mut collision_detection: EventWriter<CollisionDetectedEvent>,
) {
    if propel_snake.is_empty() {
        return;
    }
    propel_snake.clear();

    // Head → tail order
    let mut seg_query = q.p0();
    let mut segments: Vec<_> = seg_query.iter_mut().collect();

    if segments.is_empty() {
        return;
    }

    segments.sort_by_key(|(_, _, segment)| segment.index);

    // Current head position (the first entry after sorting)
    let head_pos = segments
        .first()
        .map(|(_, pos, _)| **pos)
        .expect("snake must have a head");

    let delta = match snake_head.direction {
        Direction::Up => (0, 1),
        Direction::Down => (0, -1),
        Direction::Left => (-1, 0),
        Direction::Right => (1, 0),
    };
    let new_head_x = wrap_counter(head_pos.x, delta.0, grid.size.x);
    let new_head_y = wrap_counter(head_pos.y, delta.1, grid.size.y);
    let new_head_pos = GridPosition {
        x: new_head_x,
        y: new_head_y,
    };

    //collision detection
    let snake_positions: Vec<GridPosition> = segments.iter().map(|(_, p, _)| **p).collect();

    if snake_positions
        .iter()
        .rev()
        .skip(1)
        .any(|p| p.x == new_head_pos.x && p.y == new_head_pos.y)
    {
        collision_detection.send(CollisionDetectedEvent);
        return;
    }

    // Spawn the fresh head at index 0
    commands.spawn((
        new_head_pos,
        SnakeSegment { index: 0 },
        Sprite {
            color: SNAKE_COLOR,
            custom_size: Some(Vec2::splat(grid.pixels as f32 - SNAKE_CELL_PADDING)),
            ..Default::default()
        },
        Transform::from_translation(grid.to_pixels(new_head_pos, 1.0)),
    ));

    // Shift every remaining segment forward so indices stay in order
    for (_, _, segment) in segments.iter_mut() {
        segment.index += 1;
    }

    // // Record the current tail and drop the borrow before querying food
    let tail_entity = segments.last().map(|(entity, _, _)| *entity);

    // Check if the new head position overlaps a food entity
    let mut food_consumed = false;
    let mut consumed_food = None;
    let food_query = q.p1();
    for (entity, position) in food_query.iter() {
        if position.x == new_head_pos.x && position.y == new_head_pos.y {
            food_consumed = true;
            consumed_food = Some(entity);
            increase_score.send(IncreaseScoreEvent);
            break;
        }
    }

    if let Some(_) = consumed_food {
        food_consume.send(FoodConsumedEvent);
    }

    if !food_consumed {
        if let Some(snake_tail) = tail_entity {
            commands.entity(snake_tail).despawn_recursive();
        }
    }
}