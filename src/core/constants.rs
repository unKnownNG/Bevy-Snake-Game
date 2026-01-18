use bevy::prelude::*;

pub const BOARD_SIZE: Vec2 = Vec2::new(1280.0, 720.0);

pub const GRID_SIZE: u32 = 20;
pub const GRID_PIXELS: u32 = 24;

pub const BACKGROUND_COLOR: Color = Color::srgb(13.0 / 255.0, 13.0 / 255.0, 24.0 / 255.0);
pub const CANVAS_COLOR: Color = Color::srgb(31.0 / 255.0, 31.0 / 255.0, 45.0 / 255.0);
pub const DEFAULT_TEXT_COLOR: Color = Color::srgb(200.0 / 255.0, 200.0 / 255.0, 200.0 / 255.0);
pub const FOOD_COLOR: Color = Color::srgb(92.0 / 255.0, 201.0 / 255.0, 113.0 / 255.0);
pub const SCORE_TEXT_COLOR: Color = Color::srgb(249.0 / 255.0, 218.0 / 255.0, 88.0 / 255.0);
pub const BEST_TEXT_COLOR: Color = Color::srgb(241.0 / 255.0, 158.0 / 255.0, 75.0 / 255.0);

pub const SNAKE_COLOR: Color = Color::srgb(127.0 / 255.0, 127.0 / 255.0, 130.0 / 255.0);
pub const SNAKE_CELL_PADDING: f32 = 2.0;

#[derive(Copy, Clone, Debug)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn from_key(key: &KeyCode) -> Option<Self> {
        match *key {
            KeyCode::ArrowUp => Some(Direction::Up),
            KeyCode::ArrowDown => Some(Direction::Down),
            KeyCode::ArrowRight => Some(Direction::Right),
            KeyCode::ArrowLeft => Some(Direction::Left),
            _ => None,
        }
    }
    pub fn is_opposite(&self, other: &Direction) -> bool {
        matches!(
            (*self, *other),
            (Direction::Up, Direction::Down)
                | (Direction::Down, Direction::Up)
                | (Direction::Right, Direction::Left)
                | (Direction::Left, Direction::Right)
        )
    }
}

#[derive(Debug)]
pub enum Status {
    Running,
    Paused,
    End,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_key_matches_arrow_keys() {
        assert!(matches!(
            Direction::from_key(&KeyCode::ArrowUp),
            Some(Direction::Up)
        ));
        assert!(matches!(
            Direction::from_key(&KeyCode::ArrowDown),
            Some(Direction::Down)
        ));
        assert!(matches!(
            Direction::from_key(&KeyCode::ArrowLeft),
            Some(Direction::Left)
        ));
        assert!(matches!(
            Direction::from_key(&KeyCode::ArrowRight),
            Some(Direction::Right)
        ));
    }

    #[test]
    fn from_key_ignores_non_arrow_keys() {
        assert!(Direction::from_key(&KeyCode::KeyW).is_none());
        assert!(Direction::from_key(&KeyCode::Space).is_none());
    }

    #[test]
    fn direction_opposites_detected() {
        assert!(Direction::Up.is_opposite(&Direction::Down));
        assert!(Direction::Down.is_opposite(&Direction::Up));
        assert!(Direction::Left.is_opposite(&Direction::Right));
        assert!(Direction::Right.is_opposite(&Direction::Left));
    }

    #[test]
    fn direction_non_opposites_detected() {
        assert!(!Direction::Up.is_opposite(&Direction::Right));
        assert!(!Direction::Right.is_opposite(&Direction::Up));
    }
}