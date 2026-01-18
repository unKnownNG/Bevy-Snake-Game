use bevy::prelude::*;

use crate::core::*;
use bevy::text::FontSmoothing;

pub struct ScorePlugin;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, init_score)
            .add_systems(Update, (update_score, display_score).chain());
    }
}

fn display_score(
    score: Res<Score>,
    mut q: ParamSet<(
        Query<&mut Text2d, With<ScoreText>>,
        Query<&mut Text2d, With<BestScoreText>>,
    )>,
) {
    if let Ok(mut text) = q.p0().get_single_mut() {
        text.0 = format!("{}", score.current);
    }

    if let Ok(mut text) = q.p1().get_single_mut() {
        text.0 = format!("{}", score.best);
    }
}

fn update_score(mut increase_score: EventReader<IncreaseScoreEvent>, mut score: ResMut<Score>) {
    if increase_score.is_empty() {
        return;
    }

    increase_score.clear();

    score.current += 1;
    score.best = score.best.max(score.current);
}

fn init_score(
    mut commands: Commands,
    grid: Res<GridSize>,
    score: Res<Score>,
    asset_server: Res<AssetServer>,
) {
    let font = asset_server.load("fonts/BebasNeue-Regular.ttf");
    //score label
    let score_label_offset = grid.to_pixels(
        GridPosition {
            x: grid.size.x,
            y: (grid.size.y / 2) as u32,
        },
        1.0,
    ) + Vec3::new(120.0, 100.0, 0.0);

    let score_label_style = TextFont {
        font: font.clone(),
        font_size: 24.0,
        font_smoothing: FontSmoothing::None,
        ..Default::default()
    };

    let score_label_text = "SCORE".to_string();

    commands.spawn((
        Text2d::new(score_label_text),
        score_label_style.clone(),
        TextLayout::new_with_justify(JustifyText::Center),
        TextColor(DEFAULT_TEXT_COLOR),
        Transform::from_translation(score_label_offset),
    ));

    //score value
    let score_value_offset = grid.to_pixels(
        GridPosition {
            x: grid.size.x,
            y: (grid.size.y / 2) as u32,
        },
        1.0,
    ) + Vec3::new(120.0, 0.0, 0.0);

    let score_value_style = TextFont {
        font: font.clone(),
        font_size: 150.0,
        font_smoothing: FontSmoothing::None,
        ..Default::default()
    };

    let score_value_text = format!("{}", score.current);

    commands.spawn((
        Text2d::new(score_value_text),
        score_value_style.clone(),
        TextLayout::new_with_justify(JustifyText::Center),
        TextColor(SCORE_TEXT_COLOR),
        Transform::from_translation(score_value_offset),
        ScoreText,
    ));

    //best label
    let best_label_offset = grid.to_pixels(
        GridPosition {
            x: grid.size.x,
            y: (grid.size.y / 2) as u32,
        },
        1.0,
    ) + Vec3::new(300.0, 100.0, 0.0);

    let best_label_style = TextFont {
        font: font.clone(),
        font_size: 24.0,
        font_smoothing: FontSmoothing::None,
        ..Default::default()
    };

    let best_label_text = "BEST".to_string();

    commands.spawn((
        Text2d::new(best_label_text),
        best_label_style.clone(),
        TextLayout::new_with_justify(JustifyText::Center),
        TextColor(DEFAULT_TEXT_COLOR),
        Transform::from_translation(best_label_offset),
    ));

    //best value
    let best_value_offset = grid.to_pixels(
        GridPosition {
            x: grid.size.x,
            y: (grid.size.y / 2) as u32,
        },
        1.0,
    ) + Vec3::new(300.0, 0.0, 0.0);

    let best_value_style = TextFont {
        font: font.clone(),
        font_size: 150.0,
        font_smoothing: FontSmoothing::None,
        ..Default::default()
    };

    let best_value_text = format!("{}", score.best);

    commands.spawn((
        Text2d::new(best_value_text),
        best_value_style.clone(),
        TextLayout::new_with_justify(JustifyText::Center),
        TextColor(BEST_TEXT_COLOR),
        Transform::from_translation(best_value_offset),
        BestScoreText,
    ));
}