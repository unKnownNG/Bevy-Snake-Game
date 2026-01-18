use bevy::prelude::*;
use rand::{SeedableRng, rngs::StdRng};

use super::*;

#[derive(Resource)]
pub struct GridSize {
    pub size: UVec2,
    pub pixels: u32,
}

impl GridSize {
    pub fn default() -> Self {
        return GridSize {
            size: UVec2::splat(GRID_SIZE),
            pixels: GRID_PIXELS,
        };
    }
    pub fn to_pixels(&self, position: GridPosition, z: f32) -> Vec3 {
        let half_width = (self.size.x as f32 * self.pixels as f32) / 2.0;
        let half_height = (self.size.y as f32 * self.pixels as f32) / 2.0;

        Vec3::new(
            (position.x as f32 + 0.5) * self.pixels as f32 - half_width,
            (position.y as f32 + 0.5) * self.pixels as f32 - half_height,
            z,
        )
    }
}

#[derive(Resource)]
pub struct RandomSource {
    pub rng: StdRng,
}

impl Default for RandomSource {
    fn default() -> Self {
        Self {
            rng: StdRng::from_entropy(),
        }
    }
}

#[derive(Resource)]
pub struct SnakeHead {
    pub direction: Direction,
}

impl SnakeHead {
    pub fn default() -> Self {
        Self {
            direction: Direction::Right,
        }
    }
}

#[derive(Resource)]
pub struct GameState {
    pub state: Status,
}

impl GameState {
    pub fn default() -> GameState {
        return GameState {
            state: Status::Running,
        };
    }
}

#[derive(Resource, Debug, Default)]
pub struct Score {
    pub current: u32,
    pub best: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_size_default_matches_constants() {
        let grid = GridSize::default();
        assert_eq!(grid.size, UVec2::splat(GRID_SIZE));
        assert_eq!(grid.pixels, GRID_PIXELS);
    }

    #[test]
    fn grid_size_to_pixels_centers_origin() {
        let grid = GridSize::default();
        let position = GridPosition { x: 0, y: 0 };
        let translated = grid.to_pixels(position, 5.0);

        let half_extent = (GRID_SIZE as f32 * GRID_PIXELS as f32) / 2.0;
        let expected = (0.5 * GRID_PIXELS as f32) - half_extent;
        assert_eq!(translated, Vec3::new(expected, expected, 5.0));
    }

    #[test]
    fn snake_head_default_faces_right() {
        let head = SnakeHead::default();
        assert!(matches!(head.direction, Direction::Right));
    }

    #[test]
    fn game_state_default_is_running() {
        let state = GameState::default();
        assert!(matches!(state.state, Status::Running));
    }

    #[test]
    fn score_default_is_zeroed() {
        let score = Score::default();
        assert_eq!(score.current, 0);
        assert_eq!(score.best, 0);
    }
}