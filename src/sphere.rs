use std::f32::consts::PI;
use glam::{Mat4, Vec2, Vec3};
use crate::ray::Ray;
use crate::shape::{HitRecord, Shape};
use crate::material::Material;

pub struct Sphere {
    pub center: Vec3,
    pub radius: f32,
    pub material: Material,
    pub transform: Mat4,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f32, material: Material, transform: Mat4) -> Self {
        Self { center, radius, material, transform }
    }

    pub fn spherical_uv(p: Vec3) -> Vec2 {
        let alpha = (-p.z).atan2(p.x);
        let theta = p.y.clamp(-1.0, 1.0).acos();

        let u = (alpha + PI) / (2.0 * PI);
        let v = theta / PI;

        Vec2::new(u, v)
    }
}

impl Shape for Sphere {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let oc = ray.get_origin() - self.center;
        let a = ray.get_direction().length_squared();
        let half_b = oc.dot(ray.get_direction());
        let c = oc.length_squared() - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;

        if discriminant < 0.0 {
            return None;
        }

        let sqrtd = discriminant.sqrt();
        let mut root = (-half_b - sqrtd) / a;
        if root < t_min || t_max < root {
            root = (-half_b + sqrtd) / a;
            if root < t_min || t_max < root {
                return None;
            }
        }

        let point = ray.eval(root);
        let normal = (point - self.center) / self.radius;
        let uv = Self::spherical_uv(normal);

        Some(HitRecord {
            t: root,
            point,
            normal,
            uv,
            material: self.material.clone(),
        })
    }

    fn transform(&self) -> Mat4 {
        self.transform
    }
}