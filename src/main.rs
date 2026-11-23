mod ray;
mod camera;
mod film;
mod shape;
mod sphere;
mod plane;
mod scene;
mod render;
mod material;
mod poly_mesh;
mod obj_reader;
mod texture;
mod gemstone;

use glam::{Mat4, Vec3};

use camera::Camera;
use film::Film;
use gemstone::make_gemstone;
use material::Material;
use plane::Plane;
use render::render;
use scene::Scene;

fn main() {
    let width: u32 = 800;
    let height: u32 = 600;
    let aspect_ratio = width as f32 / height as f32;

    let mut scene = Scene::new();

	scene.add_light(
		Vec3::new(-3.5, 4.5, 4.5),
		Vec3::splat(2.0),
	);

	scene.add_light(
		Vec3::new(-1.5, -0.85, 3.2),
		Vec3::new(1.2, 1.25, 1.35),
	);

    let gemstone_material = Material::new(
		Vec3::new(0.05, 0.45, 1.0),
		Vec3::new(0.85, 0.95, 1.0),
		128.0,
	)
	.with_optics(2.42, 0.85)
	.with_absorption(Vec3::new(0.01, 0.01, 0.01));

    let gemstone = make_gemstone(
        8,
        gemstone_material,
        Mat4::IDENTITY,
    );

    scene.add(Box::new(gemstone));

	let floor_material = Material::new(
		Vec3::new(0.32, 0.34, 0.38),
		Vec3::splat(0.12),
		32.0,
	);

    scene.add(Box::new(Plane::new(
        Vec3::new(0.0, -1.1, 0.0),
        Vec3::Y,
        floor_material,
        Mat4::IDENTITY,
    )));

    let camera = Camera::new(
        Vec3::new(0.0, 0.35, 3.8),
        Vec3::new(0.0, -0.2, 0.0),
        Vec3::Y,
        38.0,
        aspect_ratio,
    );

    let mut film = Film::new(width, height);

    println!("Rendering procedural gemstone...");
    render(&camera, &mut film, &scene);

    film.save_to_png("gemstone_geometry.png")
        .expect("Could not save gemstone_geometry.png");

    println!("Saved gemstone_geometry.png");
}