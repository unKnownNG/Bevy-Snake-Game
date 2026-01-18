use bevy::prelude::*;

use crate::core::*;
pub struct SharedPlugin;
impl Plugin for SharedPlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<GameStartEvent>()
            .add_event::<PropelSnakeEvent>()
            .add_event::<FoodConsumedEvent>()
            .add_event::<CollisionDetectedEvent>()
            .add_event::<IncreaseScoreEvent>()
            .insert_resource(GameState::default())
            .insert_resource(GridSize::default())
            .insert_resource(RandomSource::default())
            .insert_resource(SnakeHead::default())
            .insert_resource(Score::default());
    }
}