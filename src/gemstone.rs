use std::f32::consts::PI;

use glam::{Mat4, Vec3};

use crate::material::Material;
use crate::poly_mesh::{PolyMesh, Triangle};

fn add_ring(
    vertices: &mut Vec<Vec3>,
    segments: usize,
    radius: f32,
    y: f32,
) -> usize {
    let start = vertices.len();

    for i in 0..segments {
        let angle = 2.0 * PI * i as f32 / segments as f32;

        vertices.push(Vec3::new(
            radius * angle.cos(),
            y,
            radius * angle.sin(),
        ));
    }

    start
}

fn add_flat_triangle(
    vertices: &[Vec3],
    normals: &mut Vec<Vec3>,
    triangles: &mut Vec<Triangle>,
    a: usize,
    b: usize,
    c: usize,
) {
    let edge_a = vertices[b] - vertices[a];
    let edge_b = vertices[c] - vertices[a];
    let normal = edge_a.cross(edge_b).normalize();

    let normal_index = normals.len();
    normals.push(normal);

    // Repeating the same normal at all three vertices creates
    // flat-shaded gemstone facets.
    triangles.push(Triangle::new(
        [a, b, c],
        [normal_index, normal_index, normal_index],
    ));
}

pub fn make_gemstone(
    segments: usize,
    material: Material,
    transform: Mat4,
) -> PolyMesh {
    assert!(segments >= 3);

    let table_radius = 0.55;
    let girdle_radius = 1.0;

    let table_y = 0.45;
    let upper_girdle_y = 0.0;
    let lower_girdle_y = -0.10;
    let culet_y = -1.05;

    let mut vertices = Vec::with_capacity(3 * segments + 2);

    // Top table center.
    let table_center = vertices.len();
    vertices.push(Vec3::new(0.0, table_y, 0.0));

    // Top table ring.
    let table_ring =
        add_ring(&mut vertices, segments, table_radius, table_y);

    // Upper and lower girdle rings.
    let upper_girdle_ring =
        add_ring(&mut vertices, segments, girdle_radius, upper_girdle_y);

    let lower_girdle_ring =
        add_ring(&mut vertices, segments, girdle_radius, lower_girdle_y);

    // Bottom culet.
    let culet = vertices.len();
    vertices.push(Vec3::new(0.0, culet_y, 0.0));

    let mut normals = Vec::with_capacity(6 * segments);
    let mut triangles = Vec::with_capacity(6 * segments);

    for i in 0..segments {
        let next = (i + 1) % segments;

        let table_i = table_ring + i;
        let table_next = table_ring + next;

        let upper_i = upper_girdle_ring + i;
        let upper_next = upper_girdle_ring + next;

        let lower_i = lower_girdle_ring + i;
        let lower_next = lower_girdle_ring + next;

        // Table facets.
        add_flat_triangle(
            &vertices,
            &mut normals,
            &mut triangles,
            table_center,
            table_next,
            table_i,
        );

        // Crown facets.
        add_flat_triangle(
            &vertices,
            &mut normals,
            &mut triangles,
            table_i,
            table_next,
            upper_next,
        );

        add_flat_triangle(
            &vertices,
            &mut normals,
            &mut triangles,
            table_i,
            upper_next,
            upper_i,
        );

        // Girdle facets.
        add_flat_triangle(
            &vertices,
            &mut normals,
            &mut triangles,
            upper_i,
            upper_next,
            lower_next,
        );

        add_flat_triangle(
            &vertices,
            &mut normals,
            &mut triangles,
            upper_i,
            lower_next,
            lower_i,
        );

        // Pavilion facets.
        add_flat_triangle(
            &vertices,
            &mut normals,
            &mut triangles,
            lower_i,
            lower_next,
            culet,
        );
    }

    PolyMesh::new(
        vertices,
        normals,
        triangles,
        material,
        transform,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_expected_cut_and_outward_normals() {
        let segments = 8;

        let material = Material::new(
            Vec3::new(0.2, 0.4, 0.9),
            Vec3::splat(1.0),
            64.0,
        );

        let mesh = make_gemstone(
            segments,
            material,
            Mat4::IDENTITY,
        );

        // 1 table center + 3 rings + 1 culet.
        assert_eq!(mesh.vertices.len(), 3 * segments + 2);

        // 1 table + 2 crown + 2 girdle + 1 pavilion triangle per segment.
        assert_eq!(mesh.triangles.len(), 6 * segments);
        assert_eq!(mesh.normals.len(), 6 * segments);

        for triangle in &mesh.triangles {
            let [a, b, c] = triangle.vertex_indices;

            let geometric_normal =
                (mesh.vertices[b] - mesh.vertices[a])
                    .cross(mesh.vertices[c] - mesh.vertices[a])
                    .normalize();

            let stored_normal =
                mesh.normals[triangle.normal_indices[0]];

            assert!(
                geometric_normal.dot(stored_normal) > 0.999
            );

            let centroid =
                (mesh.vertices[a]
                    + mesh.vertices[b]
                    + mesh.vertices[c])
                    / 3.0;

            assert!(stored_normal.dot(centroid) > 0.0);
        }
    }
}