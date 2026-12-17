use super::asset::EnemyAssets;
use super::damage::{HURT_SECS, flash_intensity};
use super::material::{AtlasLayout, ElementMaterial};
use crate::audio::AudioSettings;
use crate::gameplay::animation::{Animation, CharacterAnimation, CharacterAnimationState};
use crate::gameplay::element::Element;
use crate::menu::{Menu, MenuAssets};
use crate::screen::Screen;
use bevy::input::common_conditions::input_just_pressed;
use bevy::prelude::*;

const ARG: &str = "--shader-lab";
const SPACING: Vec2 = Vec2::new(55.0, 60.0);
const STATE_KEYS: [(KeyCode, CharacterAnimationState); 5] = [
    (KeyCode::Digit1, CharacterAnimationState::Idle),
    (KeyCode::Digit2, CharacterAnimationState::Walk),
    (KeyCode::Digit3, CharacterAnimationState::Attack),
    (KeyCode::Digit4, CharacterAnimationState::Hit),
    (KeyCode::Digit5, CharacterAnimationState::Death),
];

pub fn plugin(app: &mut App) {
    if !std::env::args().any(|arg| arg == ARG) {
        return;
    }
    app.insert_resource(AudioSettings {
        music_volume: 0.0,
        ..default()
    });
    app.add_systems(
        Update,
        skip_splash.run_if(in_state(Screen::Splash).and_then(resource_exists::<MenuAssets>)),
    );
    app.add_systems(OnEnter(Screen::Title(false)), spawn_subjects);
    app.add_systems(
        Update,
        (
            close_menu.run_if(in_state(Menu::Main)),
            tick_animations,
            switch_state,
            toggle_flip.run_if(input_just_pressed(KeyCode::KeyF)),
            start_flash.run_if(input_just_pressed(KeyCode::Space)),
            apply_flash,
        )
            .run_if(in_state(Screen::Title(false))),
    );
}

#[derive(Component)]
struct Subject;

#[derive(Component)]
struct Flash(Timer);

fn skip_splash(mut next_screen: ResMut<NextState<Screen>>) {
    next_screen.set(Screen::Title(true));
}

fn close_menu(mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::None);
}

fn spawn_subjects(
    mut commands: Commands,
    enemy_assets: Res<EnemyAssets>,
    mut animations: ResMut<Assets<Animation>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ElementMaterial>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let elements = [None].into_iter().chain(Element::ALL.map(Some));
    let grid = Vec2::new(elements.clone().count() as f32, enemy_assets.types.len() as f32);
    let origin = -(grid - 1.0) * SPACING / 2.0;
    for (row, enemy) in enemy_assets.types.iter().enumerate() {
        let size = animations.get(&enemy.sprite.handle).unwrap().size.as_vec2();
        for (column, element) in elements.clone().enumerate() {
            let (sprite, animation) =
                CharacterAnimation::init(&mut animations, &mut layouts, &enemy.sprite);
            let mesh = Mesh::from(Rectangle::from_size(size))
                .translated_by((-animation.anchor * size).extend(0.0));
            let position = origin + Vec2::new(column as f32, row as f32) * SPACING;
            commands.spawn((
                Name::new(format!("{} {element:?}", enemy.name)),
                Subject,
                DespawnOnExit(Screen::Title(false)),
                Mesh2d(meshes.add(mesh)),
                MeshMaterial2d(materials.add(ElementMaterial::new(element, sprite.image))),
                AtlasLayout(sprite.texture_atlas.unwrap().layout),
                animation,
                Transform::from_translation(position.extend(0.0)),
            ));
        }
    }
}

fn tick_animations(time: Res<Time>, mut subjects: Query<&mut CharacterAnimation, With<Subject>>) {
    for mut animation in &mut subjects {
        animation.update_timer(time.delta());
    }
}

fn switch_state(
    keys: Res<ButtonInput<KeyCode>>,
    mut subjects: Query<&mut CharacterAnimation, With<Subject>>,
) {
    for (key, state) in STATE_KEYS {
        if keys.just_pressed(key) {
            for mut animation in &mut subjects {
                animation.update_state(state.clone());
            }
        }
    }
}

fn toggle_flip(mut subjects: Query<&mut CharacterAnimation, With<Subject>>) {
    for mut animation in &mut subjects {
        animation.flip_x = !animation.flip_x;
    }
}

fn start_flash(mut commands: Commands, subjects: Query<Entity, With<Subject>>) {
    for entity in &subjects {
        commands
            .entity(entity)
            .insert(Flash(Timer::from_seconds(HURT_SECS, TimerMode::Once)));
    }
}

fn apply_flash(
    time: Res<Time>,
    mut subjects: Query<(&mut Flash, &MeshMaterial2d<ElementMaterial>)>,
    mut materials: ResMut<Assets<ElementMaterial>>,
) {
    for (mut flash, material) in &mut subjects {
        flash.0.tick(time.delta());
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.params.flash = flash_intensity(flash.0.fraction());
        }
    }
}
