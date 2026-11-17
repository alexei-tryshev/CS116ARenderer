use glam::Vec3;
use crate::ray::Ray;
use crate::shape::{HitRecord, Shape};

pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<(Vec3, Vec3)>,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            shapes: Vec::new(),
            lights: Vec::new(),
        }
    }

    pub fn add(&mut self, shape: Box<dyn Shape>) {
        self.shapes.push(shape);
    }

    pub fn add_light(&mut self, position: Vec3, color: Vec3) {
        self.lights.push((position, color));
    }

    pub fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let mut closest_hit: Option<HitRecord> = None;
        let mut closest_t = t_max;

        for shape in &self.shapes {
            let inv_transform = shape.transform().inverse();
            let transformed_ray = ray.transform(inv_transform);

            if let Some(hit) = shape.hit(&transformed_ray, t_min, closest_t) {
                closest_t = hit.t;

                let world_point = shape.transform().transform_point3(hit.point);
                let world_normal = shape.transform().transform_vector3(hit.normal).normalize();

                closest_hit = Some(HitRecord {
                    t: hit.t,
                    point: world_point,
                    normal: world_normal,
                    uv: hit.uv,
                    material: hit.material,
                });
            }
        }

        closest_hit
    }
}