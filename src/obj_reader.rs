use std::fs;

use glam::{Mat4, Vec3};

use crate::material::Material;
use crate::poly_mesh::{PolyMesh, Triangle};

pub fn load_obj(
	file: &str,
	material: Material,
	transform: Mat4,
) -> Result<PolyMesh, String> {
	let contents = fs::read_to_string(file)
		.map_err(|error| {
			format!(
				"Could not read OBJ file"
			)
		})?;

	parse_obj(&contents, material, transform)
}


pub fn parse_obj(
	contents: &str,
	material: Material,
	transform: Mat4,
) -> Result<PolyMesh, String> {
	let mut vertices: Vec<Vec3> = Vec::new();
	let mut normals: Vec<Vec3> = Vec::new();
	let mut triangles: Vec<Triangle> = Vec::new();

	for (line, original_line) in contents.lines().enumerate() {
		let line_number = line + 1;


		let line_no_comment =
			original_line.split('#').next().unwrap();

		let parts: Vec<&str> =
			line_no_comment.split_whitespace().collect();

		if parts.is_empty() {
			continue;
		}

		match parts[0] {
			"v" => {
				if parts.len() < 4 {
					return Err(format!("vertex requires x, y, and z."));
				}

				let x = parse_float(parts[1], line_number, "vertex")?;
				let y = parse_float(parts[2], line_number, "vertex")?;
				let z = parse_float(parts[3], line_number, "vertex")?;

				vertices.push(Vec3::new(x, y, z));
			}

			"vn" => {
				if parts.len() < 4 {
					return Err(format!(
						"Line {}: normal requires x, y, and z.",
						line_number
					));
				}

				let x = parse_float(parts[1], line_number, "normal")?;
				let y = parse_float(parts[2], line_number, "normal")?;
				let z = parse_float(parts[3], line_number, "normal")?;

				normals.push(Vec3::new(x, y, z));
			}

			"f" => {
				if parts.len() != 4 {
					return Err(format!(
						"Line {}: only triangular faces are supported.",
						line_number
					));
				}

				let mut vertex_indices = [0usize; 3];
				let mut normal_indices = [0usize; 3];

				for i in 0..3 {
					let (vertex_index, normal_index) =
						parse_face_vertex(parts[i + 1], line_number)?;

					vertex_indices[i] = convert_obj_index(
						vertex_index,
						vertices.len(),
						"vertex",
						line_number,
					)?;

					normal_indices[i] = convert_obj_index(
						normal_index,
						normals.len(),
						"normal",
						line_number,
					)?;
				}

				triangles.push(Triangle::new(
					vertex_indices,
					normal_indices,
				));
			}

			"vt" | "o" | "g" | "s" | "usemtl" | "mtllib" => {}

			_ => {}
		}
	}

	if vertices.is_empty() {
		return Err("The OBJ file contains no vertices.".to_string());
	}

	if normals.is_empty() {
		return Err("The OBJ file contains no vertex normals.".to_string());
	}

	if triangles.is_empty() {
		return Err("The OBJ file contains no triangles.".to_string());
	}

	Ok(PolyMesh::new(
		vertices,
		normals,
		triangles,
		material,
		transform,
	))
}


fn parse_float(
	text: &str,
	line_number: usize,
	value_name: &str,
) -> Result<f32, String> {
	text.parse::<f32>().map_err(|_| {
		format!(
			"Line {}: '{}' is not a valid {} value.",
			line_number, text, value_name
		)
	})
}


fn parse_face_vertex(
	token: &str,
	line_number: usize,
) -> Result<(usize, usize), String> {
	let pieces: Vec<&str> = token.split('/').collect();

	if pieces.len() != 3 {
		return Err(format!(
			"Line {}: face '{}' must use vertex//normal \
			 or vertex/texture/normal format.",
			line_number, token
		));
	}

	if pieces[0].is_empty() || pieces[2].is_empty() {
		return Err(format!(
			"Line {}: face '{}' is missing a vertex or normal index.",
			line_number, token
		));
	}

	let vertex_index = pieces[0].parse::<usize>().map_err(|_| {
		format!(
			"Line {}: '{}' is not a valid vertex index.",
			line_number, pieces[0]
		)
	})?;

	let normal_index = pieces[2].parse::<usize>().map_err(|_| {
		format!(
			"Line {}: '{}' is not a valid normal index.",
			line_number, pieces[2]
		)
	})?;

	Ok((vertex_index, normal_index))
}

fn convert_obj_index(
	obj_index: usize,
	array_length: usize,
	index_name: &str,
	line_number: usize,
) -> Result<usize, String> {
	if obj_index == 0 || obj_index > array_length {
		return Err(format!(
			"Line {}: {} index {} is invalid.",
			line_number, index_name, obj_index
		));
	}

	Ok(obj_index - 1)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn test_material() -> Material {
		Material::new(
			Vec3::new(0.8, 0.8, 0.8),
			Vec3::ZERO,
			1.0,
		)
	}

	#[test]
	fn reads_triangle_with_normals() {
		let obj_contents = "\
v 0.0 0.0 0.0
v 1.0 0.0 0.0
v 0.0 1.0 0.0
vn 0.0 0.0 1.0
f 1//1 2//1 3//1
";

		let mesh = parse_obj(
			obj_contents,
			test_material(),
			Mat4::IDENTITY,
		)
		.unwrap();

		assert_eq!(mesh.vertices.len(), 3);
		assert_eq!(mesh.normals.len(), 1);
		assert_eq!(mesh.triangles.len(), 1);

		assert_eq!(
			mesh.triangles[0].vertex_indices,
			[0, 1, 2]
		);

		assert_eq!(
			mesh.triangles[0].normal_indices,
			[0, 0, 0]
		);
	}

	#[test]
	fn ignores_texture_indices() {
		let obj_contents = "\
v 0.0 0.0 0.0
v 1.0 0.0 0.0
v 0.0 1.0 0.0
vt 0.0 0.0
vt 1.0 0.0
vt 0.0 1.0
vn 0.0 0.0 1.0
f 1/1/1 2/2/1 3/3/1
";

		let mesh = parse_obj(
			obj_contents,
			test_material(),
			Mat4::IDENTITY,
		)
		.unwrap();

		assert_eq!(mesh.triangles.len(), 1);
		assert_eq!(
			mesh.triangles[0].vertex_indices,
			[0, 1, 2]
		);
	}

	#[test]
	fn rejects_quadrilateral_faces() {
		let obj_contents = "\
v 0.0 0.0 0.0
v 1.0 0.0 0.0
v 1.0 1.0 0.0
v 0.0 1.0 0.0
vn 0.0 0.0 1.0
f 1//1 2//1 3//1 4//1
";

		let result = parse_obj(
			obj_contents,
			test_material(),
			Mat4::IDENTITY,
		);

		assert!(result.is_err());
	}
}