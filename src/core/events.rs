use bevy::prelude::*;

#[derive(Event, Default)]
pub struct GameStartEvent;
#[derive(Event, Default)]
pub struct PropelSnakeEvent;

#[derive(Event, Default)]
pub struct IncreaseScoreEvent;

#[derive(Event, Default)]
pub struct FoodConsumedEvent;

#[derive(Event, Default)]
pub struct CollisionDetectedEvent;