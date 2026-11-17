use glam::{Mat4, Vec2, Vec3};
use crate::ray::Ray;
use crate::shape::{HitRecord, Shape};
use crate::material::Material;

pub struct Plane {
    pub center: Vec3,
    pub normal: Vec3,
    pub material: Material,
    pub transform: Mat4,
}

impl Plane {
    pub fn new(center: Vec3, normal: Vec3, material: Material, transform: Mat4) -> Self {
        Self {
            center,
            normal: normal.normalize(),
            material,
            transform,
        }
    }
}

impl Shape for Plane {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let denom = self.normal.dot(ray.get_direction());
        if denom.abs() > 1e-6 {
            let t = (self.center - ray.get_origin()).dot(self.normal) / denom;
            if t > t_min && t < t_max {
                let point = ray.eval(t);
                let uv = Vec2::new(point.x - self.center.x, point.z - self.center.z);
                return Some(HitRecord {
                    t,
                    point,
                    normal: self.normal,
                    uv,
                    material: self.material.clone(),
                });
            }
        }
        None
    }

    fn transform(&self) -> Mat4 {
        self.transform
    }
}