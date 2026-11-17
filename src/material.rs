use std::sync::Arc;
use glam::{Vec2, Vec3};
use crate::texture::Texture;

#[derive(Clone, Debug)]
pub struct Material {
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,
    pub texture: Option<Arc<Texture>>,
}

impl Material {
    pub fn new(diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        Self {
            diffuse,
            specular,
            shininess,
            texture: None,
        }
    }

    pub fn with_texture(
        diffuse: Vec3,
        specular: Vec3,
        shininess: f32,
        texture: Arc<Texture>,
    ) -> Self {
        Self {
            diffuse,
            specular,
            shininess,
            texture: Some(texture),
        }
    }
}

pub fn calculate_lighting(
    material: &Material,
    hit_point: Vec3,
    normal: Vec3,
    uv: Vec2,
    view_pos: Vec3,
    lights: &[(Vec3, Vec3, bool)],
) -> Vec3 {
    let kd = match &material.texture {
        Some(tex) => material.diffuse * tex.sample(uv),
        None => material.diffuse,
    };

    let mut full_color = kd * 0.1;
    let view_direction = (view_pos - hit_point).normalize();
    let n = normal.normalize();

    for (light_pos, light_color, is_shadowed) in lights {
        if *is_shadowed {
            continue;
        }
        let light_dir = (*light_pos - hit_point).normalize();

        let n_dot_l = n.dot(light_dir).max(0.0);
        let diffuse = kd * n_dot_l * *light_color;

        let mut specular = Vec3::ZERO;
        if n_dot_l > 0.0 {
            let half_vector = (light_dir + view_direction).normalize();
            let n_dot_h = n.dot(half_vector).max(0.0);
            specular = material.specular * n_dot_h.powf(material.shininess) * *light_color;
        }
        full_color += diffuse + specular;
    }

    full_color
}