use crate::audio::{AudioSettings, sound_fx};
use crate::gameplay::animation::CharacterAnimation;
use crate::gameplay::enemy::asset::{Enemy, EnemyAssets};
use crate::gameplay::enemy::material::ElementMaterial;
use crate::gameplay::health::Health;
use crate::gameplay::movement::MovementController;
use crate::hud::elimination::EliminationCount;
use crate::screen::Screen;
use crate::{AppSystems, PausableSystems};
use avian2d::prelude::LinearVelocity;
use bevy::prelude::*;
use rand::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            update_damage_timer.in_set(AppSystems::TickTimers),
            (check_damage, flash_when_hurt).in_set(AppSystems::Update),
        )
            .in_set(PausableSystems)
            .run_if(in_state(Screen::Gameplay(false))),
    );
}

pub const HURT_SECS: f32 = 0.15;

#[derive(Component, Reflect)]
pub struct Hurt {
    pub timer: Timer,
    pub dead: bool,
}

#[derive(Event)]
pub struct EnemyDeathEvent {
    pub pos: Vec2,
}

fn check_damage(
    mut commands: Commands,
    enemy_assets: Res<EnemyAssets>,
    audio_settings: Res<AudioSettings>,
    mut elimination_count: ResMut<EliminationCount>,
    enemies: Query<
        (Entity, &Health, &mut LinearVelocity, &GlobalTransform),
        (With<Enemy>, Changed<Health>),
    >,
) {
    for (entity, health, mut vel, position) in enemies {
        if health.current == health.max {
            continue;
        }
        let dead = health.is_dead();
        if dead {
            commands.trigger(EnemyDeathEvent {
                pos: position.translation().truncate(),
            });
        }
        let mut entity = commands.entity(entity);
        if dead {
            elimination_count.0 += 1;
            entity.remove::<Enemy>();
            entity.remove::<Health>();
            entity.remove::<MovementController>();
            entity.remove::<CharacterAnimation>();
            vel.0 = Vec2::ZERO;
        }
        entity.insert(Hurt {
            timer: Timer::from_seconds(HURT_SECS, TimerMode::Once),
            dead,
        });
        let sound = enemy_assets.hit_sounds.choose(&mut rand::rng()).unwrap();
        commands.spawn(sound_fx(sound.handle.clone(), &audio_settings));
    }
}

fn update_damage_timer(mut commands: Commands, time: Res<Time>, hurts: Query<(Entity, &mut Hurt)>) {
    for (e, mut hurt) in hurts {
        hurt.timer.tick(time.delta());
        if hurt.timer.just_finished() {
            if hurt.dead {
                commands.entity(e).despawn();
            } else {
                commands.entity(e).remove::<Hurt>();
            }
        }
    }
}

fn flash_when_hurt(
    enemies: Query<(&Hurt, &MeshMaterial2d<ElementMaterial>)>,
    mut materials: ResMut<Assets<ElementMaterial>>,
) {
    for (hurt, material) in &enemies {
        let Some(mut material) = materials.get_mut(&material.0) else {
            continue;
        };
        material.params.flash = flash_intensity(hurt.timer.fraction());
    }
}

pub fn flash_intensity(progress: f32) -> f32 {
    const STEPS: &[f32] = &[2.0, 2.0, 50.0, 50., 5.0, 3.0, 2.0, 1.0, 1.0];
    let index = ((progress * STEPS.len() as f32) as usize).min(STEPS.len() - 1);
    STEPS[index]
}
