use crate::asset_tracking::LoadResource;
use crate::gameplay::affix::asset::{AffixAssets, Elite};
use crate::gameplay::animation::Animation;
use crate::gameplay::level::RandomSeed;
use bevy::prelude::*;
use rand::prelude::IndexedRandom;
use ron_asset_manager::Shandle;
use ron_asset_manager::prelude::RonAsset;
use serde::Deserialize;

pub fn plugin(app: &mut App) {
    app.load_resource::<EnemyAssets>("enemy.ron");
}

#[derive(Component, Reflect)]
pub struct Enemy {
    pub weight: u32,
}

#[derive(Component, Reflect, Debug)]
pub struct Damage {
    pub damage: f32,
    pub cooldown: f32,
}

#[derive(Component, Reflect, Debug)]
pub struct DamageCooldown {
    pub timer: Timer,
}

#[derive(Resource, Asset, RonAsset, TypePath, Deserialize, Debug, Clone)]
pub struct EnemyAssets {
    #[asset]
    pub types: Vec<EnemyType>,
    #[asset]
    pub hit_sounds: Vec<Shandle<AudioSource>>,
    pub rarity_step_secs: u32,
    pub spawn_interval_secs: f32,
    pub max_weight: u32,
    pub max_weight_per_sec: f32,
    pub max_weight_per_step: u32,
}

#[derive(RonAsset, Deserialize, Debug, Clone)]
pub struct EnemyType {
    pub name: String,
    pub rarity: u32,
    pub rarity_growth: u32,
    pub max_speed: f32,
    pub max_health: f32,
    pub weight: u32,
    pub damage: f32,
    pub cooldown: f32,
    pub affix_chance: f32,
    #[serde(default)]
    pub scale: f32,
    #[asset]
    pub sprite: Shandle<Animation>,
}

impl EnemyType {
    pub fn rarity_at(&self, step: u32) -> u32 {
        self.rarity + self.rarity_growth * step
    }

    pub fn modify(&mut self, elite: &Elite) {
        let Some(m) = elite.modifier.as_ref() else {
            return;
        };
        self.max_speed = self.max_speed * m.modifier.speed;
        self.max_health = self.max_health * m.modifier.health;
        self.scale = self.scale * m.modifier.scale;
        self.damage = self.damage * m.modifier.damage;
    }
}

impl EnemyAssets {
    pub fn random(
        &self,
        step: u32,
        affix_assets: &AffixAssets,
        rng: &mut RandomSeed,
    ) -> Option<(&EnemyType, Elite)> {
        let Ok(enemy_type) = self
            .types
            .choose_weighted(&mut rng.0, |t| t.rarity_at(step))
        else {
            return None;
        };

        let elite = Elite::random(rng, affix_assets);
        Some((enemy_type, elite))
    }

    pub fn max_weight_at(&self, elapsed: f32, step: u32) -> u32 {
        self.max_weight
            + (self.max_weight_per_sec * elapsed) as u32
            + self.max_weight_per_step * step
    }
}
