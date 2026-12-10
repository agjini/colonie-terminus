use crate::asset_tracking::LoadResource;
use crate::audio::{Tracks, track};
use crate::gameplay::animation::Animation;
use crate::gameplay::enemy::enemy_root;
use crate::gameplay::loot::loot_root;
use crate::gameplay::player::asset::PlayerAssets;
use crate::gameplay::player::spawn_player;
use crate::gameplay::player::weapon::{WeaponAssets, bullet_root};
use crate::gameplay::tilemap::asset::TilesetAssets;
use crate::gameplay::tilemap::spawn_tilemap;
use crate::screen::Screen;
use bevy::prelude::*;
use rand::prelude::StdRng;
use rand::rngs::ThreadRng;
use rand::{Rng, SeedableRng};
use ron_asset_manager::Shandle;
use ron_asset_manager::prelude::RonAsset;
use serde::Deserialize;
use std::ops::{Deref, DerefMut};

#[derive(Component, Reflect)]
pub struct TilemapOrigin;

#[derive(Component, Reflect)]
pub struct WorldEntity;

#[derive(Resource)]
pub struct RandomSeed(pub StdRng);

pub fn plugin(app: &mut App) {
    app.load_resource::<LevelAssets>("level.ron");
    app.add_systems(OnEnter(Screen::Gameplay(false)), spawn_level);
}

#[derive(Resource, Asset, RonAsset, TypePath, Deserialize, Clone, Debug)]
pub struct LevelAssets {
    #[asset]
    pub musics: Tracks,
    #[asset]
    pub game_over: Shandle<AudioSource>,
    #[serde(default = "random_seed")]
    pub seed: u32,
    pub planet_width: u32,
    pub planet_height: u32,
}

#[derive(Component, Reflect)]
pub struct GameplayMusic;

fn random_seed() -> u32 {
    ThreadRng::default().next_u32()
}

fn spawn_level(
    mut commands: Commands,
    level_assets: Res<LevelAssets>,
    tileset_assets: Res<TilesetAssets>,
    player_assets: Res<PlayerAssets>,
    weapon_assets: Res<WeaponAssets>,
    mut camera: Single<&mut Transform, With<Camera2d>>,
    mut animations: ResMut<Assets<Animation>>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    info!("Loading level with seed: {}", level_assets.seed);
    camera.translation = Vec3::ZERO;

    let rng = StdRng::seed_from_u64(level_assets.seed as u64);

    commands.insert_resource(RandomSeed(rng));

    commands
        .spawn((
            Name::new("Level"),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(Screen::Gameplay(false)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Name::new("Gameplay Music"),
                GameplayMusic,
                track(level_assets.musics.clone()),
            ));

            spawn_player(
                parent,
                &player_assets,
                &weapon_assets,
                &mut meshes,
                &mut materials,
                &mut animations,
                &mut texture_atlas_layouts,
            );
            parent.spawn(enemy_root());
            parent.spawn(loot_root());
            parent.spawn(bullet_root());

            spawn_tilemap(parent, &level_assets, &tileset_assets, &mut images);
        });
}

impl Deref for RandomSeed {
    type Target = StdRng;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for RandomSeed {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
