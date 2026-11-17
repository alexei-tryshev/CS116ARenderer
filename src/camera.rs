use glam::Vec3;
use crate::ray::Ray;

pub struct Camera {
    origin: Vec3,
    lower_left_corner: Vec3,
    horizontal: Vec3,
    vertical: Vec3,
}

impl Camera {
    pub fn new(eye: Vec3, target: Vec3, up: Vec3, vfov: f32, aspect_ratio: f32) -> Self {
        let theta = vfov.to_radians();
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h;
        let viewport_width = aspect_ratio * viewport_height;

        let w = (eye - target).normalize(); 
        let u = up.cross(w).normalize();    
        let v = w.cross(u);                 

        let origin = eye;
        let horizontal = viewport_width * u;
        let vertical = viewport_height * v;
        let lower_left_corner = origin - (horizontal / 2.0) - (vertical / 2.0) - w;

        Self {
            origin,
            lower_left_corner,
            horizontal,
            vertical,
        }
    }

    pub fn get_ray(&self, s: f32, t: f32) -> Ray {
        let direction = self.lower_left_corner + (s * self.horizontal) + (t * self.vertical) - self.origin;
        Ray::new(self.origin, direction.normalize())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_camera_corners() {
        let eye = Vec3::new(0.0, 0.0, 0.0);
        let target = Vec3::new(0.0, 0.0, -1.0);
        let up = Vec3::new(0.0, 1.0, 0.0);
        
        let cam = Camera::new(eye, target, up, 90.0, 2.0);

        let bottom_left = cam.get_ray(0.0, 0.0);
        assert!(bottom_left.get_direction().distance(Vec3::new(-2.0, -1.0, -1.0).normalize()) < 1e-5);

        let bottom_right = cam.get_ray(1.0, 0.0);
        assert!(bottom_right.get_direction().distance(Vec3::new(2.0, -1.0, -1.0).normalize()) < 1e-5);

        let top_left = cam.get_ray(0.0, 1.0);
        assert!(top_left.get_direction().distance(Vec3::new(-2.0, 1.0, -1.0).normalize()) < 1e-5);

        let top_right = cam.get_ray(1.0, 1.0);
        assert!(top_right.get_direction().distance(Vec3::new(2.0, 1.0, -1.0).normalize()) < 1e-5);
    }
}