use crate::gameplay::animation::CharacterAnimation;
use crate::gameplay::element::Element;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

pub fn plugin(app: &mut App) {
    app.add_plugins(Material2dPlugin::<ElementMaterial>::default());
    app.add_systems(PostUpdate, update_material_frame);
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct ElementMaterial {
    #[uniform(0)]
    pub params: ElementParams,
    #[texture(1)]
    #[sampler(2)]
    pub texture: Handle<Image>,
}

#[derive(ShaderType, Clone, Copy)]
pub struct ElementParams {
    pub tint: LinearRgba,
    pub uv_rect: Vec4,
    pub flash: f32,
    pub flip_x: u32,
}

impl Material2d for ElementMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/element.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

impl ElementMaterial {
    pub fn new(element: Option<Element>, texture: Handle<Image>) -> Self {
        Self {
            params: ElementParams {
                tint: element.map_or(LinearRgba::NONE, Element::color),
                uv_rect: Vec4::new(0.0, 0.0, 1.0, 1.0),
                flash: 1.0,
                flip_x: 0,
            },
            texture,
        }
    }
}

#[derive(Component)]
pub struct AtlasLayout(pub Handle<TextureAtlasLayout>);

fn update_material_frame(
    query: Query<(
        &CharacterAnimation,
        &AtlasLayout,
        &MeshMaterial2d<ElementMaterial>,
    )>,
    layouts: Res<Assets<TextureAtlasLayout>>,
    mut materials: ResMut<Assets<ElementMaterial>>,
) {
    for (animation, layout, material) in &query {
        let Some(layout) = layouts.get(&layout.0) else {
            continue;
        };
        let Some(mut material) = materials.get_mut(&material.0) else {
            continue;
        };
        let rect = layout.textures[animation.get_atlas_index()].as_rect();
        let size = layout.size.as_vec2();
        material.params.uv_rect = Vec4::new(
            rect.min.x / size.x,
            rect.min.y / size.y,
            rect.max.x / size.x,
            rect.max.y / size.y,
        );
        material.params.flip_x = animation.flip_x as u32;
    }
}
