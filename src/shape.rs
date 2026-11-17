use glam::{Mat4, Vec2, Vec3};
use crate::ray::Ray;
use crate::material::Material;

pub struct HitRecord {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub material: Material,
}

pub trait Shape {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord>;
    fn transform(&self) -> Mat4;
}