use glam::{Mat4, Vec3};
use std::fmt;


pub struct Ray {
	origin: Vec3, 
	direction: Vec3
}

impl Ray {
	pub fn new (origin:Vec3, direction: Vec3) -> Self {
		Self { origin, direction }
	}
	
	pub fn get_origin(&self) -> Vec3 {
		self.origin
	}
	
	pub fn get_direction(&self) -> Vec3 {
		self.direction
	}
	
	pub fn eval(&self, t:f32) -> Vec3 {
		self.origin + t * self.direction
	}
	
	pub fn transform (&self, matrix:Mat4) -> Self {
		Self {
			origin: matrix.transform_point3(self.origin),
			direction: matrix.transform_vector3(self.direction),
		}
	}
	
}

impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Ray(origin: [{}, {}, {}], direction: [{}, {}, {}])",
            self.origin.x,
            self.origin.y,
            self.origin.z,
            self.direction.x,
            self.direction.y,
            self.direction.z
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_ray_and_returns_its_members() {
        let origin = Vec3::new(1.0, 2.0, 3.0);
        let direction = Vec3::new(4.0, 5.0, 6.0);

        let ray = Ray::new(origin, direction);

        assert_eq!(ray.get_origin(), origin);
        assert_eq!(ray.get_direction(), direction);
    }

    #[test]
    fn evaluates_point_at_zero() {
        let ray = Ray::new(
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(4.0, 5.0, 6.0),
        );

        assert_eq!(ray.eval(0.0), Vec3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn evaluates_point_at_positive_t() {
        let ray = Ray::new(
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(2.0, 0.0, -1.0),
        );

        assert_eq!(ray.eval(2.0), Vec3::new(5.0, 2.0, 1.0));
    }

    #[test]
    fn evaluates_point_at_negative_t() {
        let ray = Ray::new(
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(2.0, 0.0, -1.0),
        );

        assert_eq!(ray.eval(-1.0), Vec3::new(-1.0, 2.0, 4.0));
    }

    #[test]
    fn translation_changes_origin() {
        let ray = Ray::new(
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(2.0, 0.0, -1.0),
        );

        let translation =
            Mat4::from_translation(Vec3::new(10.0, 20.0, 30.0));

        let transformed = ray.transform(translation);

        assert_eq!(transformed.get_origin(), Vec3::new(11.0, 22.0, 33.0));
        assert_eq!(transformed.get_direction(), Vec3::new(2.0, 0.0, -1.0));
    }
}
