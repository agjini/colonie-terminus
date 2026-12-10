use crate::asset_tracking::LoadResource;
use crate::gameplay::element::Element;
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
    modifier: Option<AffixAsset>,
    element: Option<Element>,
}

#[derive(Resource, Asset, RonAsset, TypePath, Deserialize, Debug, Clone)]
pub struct AffixAssets(Vec<AffixAsset>);

#[derive(Deserialize, Debug, Clone, Reflect)]
pub struct AffixAsset {
    pub name: String,
    pub weight_multiplier: f32,
    pub modifiers: Vec<Modifier>,
}

#[derive(Deserialize, Debug, Clone, Reflect)]
pub enum Modifier {
    Scale(f32),
    Health(f32),
    Damage(f32),
    Speed(f32),
}

impl Elite {
    pub fn random(rng: &mut RandomSeed, affix_assets: &AffixAssets) -> Self {
        if !rng.0.random_bool(0.01) {
            Self::default()
        } else {
            let modifier = affix_assets.0.choose(&mut rng.0);
            Self(modifier)
        }
    }
}
