use crate::asset_tracking::LoadResource;
use crate::gameplay::element::Element;
use crate::gameplay::enemy::asset::EnemyType;
use crate::gameplay::level::RandomSeed;
use bevy::prelude::*;
use rand::RngExt;
use rand::prelude::IndexedRandom;
use ron_asset_manager::prelude::RonAsset;
use serde::Deserialize;

pub fn plugin(app: &mut App) {
    app.load_resource::<AffixAssets>("affix.ron");
}

#[derive(Component, Reflect, Default)]
pub struct Elite {
    pub modifier: Option<AffixAsset>,
    pub element: Option<Element>,
}

impl Elite {
    pub fn compute_weight(&self, enemy_base_weight: u32) -> u32 {
        let multiplier = self.modifier.as_ref().map_or(1.0, |m| m.weight_multiplier);
        (enemy_base_weight as f32 * multiplier).round() as u32
    }
}

#[derive(Resource, Asset, RonAsset, TypePath, Deserialize, Debug, Clone)]
pub struct AffixAssets(Vec<AffixAsset>);

#[derive(Deserialize, Debug, Clone, Reflect)]
pub struct AffixAsset {
    pub name: String,
    pub weight_multiplier: f32,
    pub modifier: Modifier,
}

#[derive(Deserialize, Debug, Clone, Reflect)]
pub struct Modifier {
    pub scale: f32,
    pub health: f32,
    pub damage: f32,
    pub speed: f32,
}

impl Elite {
    pub fn random(rng: &mut RandomSeed, affix_assets: &AffixAssets) -> Self {
        if !rng.0.random_bool(0.2) {
            Self::default()
        } else {
            let modifier = affix_assets.0.choose(&mut rng.0).cloned();
            let element = Element::random(&mut rng.0);
            Self { modifier, element }
        }
    }
}
