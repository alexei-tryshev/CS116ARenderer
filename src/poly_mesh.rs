use glam::{Mat4, Vec2, Vec3};
use crate::material::Material;
use crate::ray::Ray;
use crate::shape::{HitRecord, Shape};

const EPSILON: f32 = 0.0000001;

#[derive(Clone, Copy, Debug)]
pub struct Triangle {
    pub vertex_indices: [usize; 3],
    pub normal_indices: [usize; 3],
}

impl Triangle {
    pub fn new(
        vertex_indices: [usize; 3],
        normal_indices: [usize; 3],
    ) -> Self {
        Self {
            vertex_indices,
            normal_indices,
        }
    }

    pub fn vertices(&self, vertex_array: &[Vec3]) -> [Vec3; 3] {
        [
            vertex_array[self.vertex_indices[0]],
            vertex_array[self.vertex_indices[1]],
            vertex_array[self.vertex_indices[2]],
        ]
    }

    pub fn normals(&self, normal_array: &[Vec3]) -> [Vec3; 3] {
        [
            normal_array[self.normal_indices[0]],
            normal_array[self.normal_indices[1]],
            normal_array[self.normal_indices[2]],
        ]
    }

    pub fn hit(
        &self,
        ray: &Ray,
        vertex_array: &[Vec3],
        normal_array: &[Vec3],
        t_min: f32,
        t_max: f32,
    ) -> Option<TriangleHit> {
        let [v0, v1, v2] = self.vertices(vertex_array);
        let edge1 = v1 - v0;
        let edge2 = v2 - v0;
        let h = ray.get_direction().cross(edge2);
        let a = edge1.dot(h);

        if a.abs() < EPSILON {
            return None;
        }

        let f = 1.0 / a;
        let s = ray.get_origin() - v0;
        let u = f * s.dot(h);
        if u < 0.0 || u > 1.0 {
            return None;
        }

        let q = s.cross(edge1);
        let v = f * ray.get_direction().dot(q);
        if v < 0.0 || u + v > 1.0 {
            return None;
        }

        let t = f * edge2.dot(q);
        if t < t_min || t > t_max {
            return None;
        }

        let point = ray.eval(t);
        let w = 1.0 - u - v;
        let [n0, n1, n2] = self.normals(normal_array);
        let interpolated_normal = n0 * w + n1 * u + n2 * v;
        let normal = interpolated_normal.normalize();

        Some(TriangleHit {
            t,
            point,
            normal,
            uv: Vec2::new(u, v),
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TriangleHit {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
}

#[derive(Clone, Copy, Debug)]
pub struct TriangleData {
    pub vertices: [Vec3; 3],
    pub normals: [Vec3; 3],
}

pub struct PolyMesh {
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<Triangle>,
    pub material: Material,
    pub transform: Mat4,
}

impl PolyMesh {
    pub fn new(
        vertices: Vec<Vec3>,
        normals: Vec<Vec3>,
        triangles: Vec<Triangle>,
        material: Material,
        transform: Mat4,
    ) -> Self {
        Self {
            vertices,
            normals,
            triangles,
            material,
            transform,
        }
    }

    pub fn add_vertex(&mut self, vertex: Vec3) -> usize {
        self.vertices.push(vertex);
        self.vertices.len() - 1
    }

    pub fn add_normal(&mut self, normal: Vec3) -> usize {
        self.normals.push(normal);
        self.normals.len() - 1
    }

    pub fn add_triangle(&mut self, triangle: Triangle) {
        self.triangles.push(triangle);
    }

    pub fn iter_triangles(&self) -> impl Iterator<Item = TriangleData> + '_ {
        self.triangles.iter().map(|triangle| TriangleData {
            vertices: triangle.vertices(&self.vertices),
            normals: triangle.normals(&self.normals),
        })
    }
}

impl Shape for PolyMesh {
    fn hit(
        &self,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> Option<HitRecord> {
        let mut closest_hit: Option<HitRecord> = None;
        let mut closest_t = t_max;

        for triangle in &self.triangles {
            if let Some(triangle_hit) = triangle.hit(
                ray,
                &self.vertices,
                &self.normals,
                t_min,
                closest_t,
            ) {
                closest_t = triangle_hit.t;
                closest_hit = Some(HitRecord {
                    t: triangle_hit.t,
                    point: triangle_hit.point,
                    normal: triangle_hit.normal,
                    uv: triangle_hit.uv,
                    material: self.material.clone(),
                });
            }
        }
        closest_hit
    }

    fn transform(&self) -> Mat4 {
        self.transform
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangle_iteration_fetches_vertices_and_normals() {
        let normal_a = Vec3::new(0.0, 0.0, 1.0);
        let normal_b = Vec3::new(0.0, 0.0, -1.0);
        let vertices = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let normals = vec![normal_a, normal_b];
        let triangles = vec![
            Triangle::new([0, 1, 2], [0, 0, 0]),
            Triangle::new([0, 2, 3], [1, 1, 1]),
        ];
        let mesh = PolyMesh::new(
            vertices,
            normals,
            triangles,
            Material::new(
                Vec3::new(0.8, 0.8, 0.8),
                Vec3::ZERO,
                1.0,
            ),
            Mat4::IDENTITY,
        );
        let triangle_data: Vec<TriangleData> =
            mesh.iter_triangles().collect();
        assert_eq!(triangle_data.len(), 2);
        assert_eq!(
            triangle_data[0].vertices[0],
            Vec3::new(0.0, 0.0, 0.0)
        );
        assert_eq!(triangle_data[0].normals[0], normal_a);
        assert_eq!(
            triangle_data[1].vertices[0],
            Vec3::new(0.0, 0.0, 0.0)
        );
        assert_eq!(triangle_data[1].normals[0], normal_b);
    }

    #[test]
    fn mesh_can_be_built_incrementally() {
        let mut mesh = PolyMesh::new(
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Material::new(
                Vec3::new(0.8, 0.8, 0.8),
                Vec3::ZERO,
                1.0,
            ),
            Mat4::IDENTITY,
        );
        let v0 = mesh.add_vertex(Vec3::new(0.0, 0.0, 0.0));
        let v1 = mesh.add_vertex(Vec3::new(1.0, 0.0, 0.0));
        let v2 = mesh.add_vertex(Vec3::new(0.0, 1.0, 0.0));
        let n0 = mesh.add_normal(Vec3::new(0.0, 0.0, 1.0));
        mesh.add_triangle(Triangle::new(
            [v0, v1, v2],
            [n0, n0, n0],
        ));
        assert_eq!(mesh.vertices.len(), 3);
        assert_eq!(mesh.normals.len(), 1);
        assert_eq!(mesh.triangles.len(), 1);
    }
}