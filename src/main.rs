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
use std::fs;

fn diamond_material() -> Material {
    Material::new(
        Vec3::new(0.82, 0.88, 0.98),
        Vec3::splat(1.0),
        256.0,
    )
    .with_optics(2.42, 0.95)
    .with_absorption(Vec3::new(
        0.015,
        0.015,
        0.015,
    ))
}

fn sapphire_material() -> Material {
    Material::new(
        Vec3::new(0.03, 0.20, 0.95),
        Vec3::new(0.75, 0.90, 1.0),
        256.0,
    )
    .with_optics(1.77, 0.90)
    .with_absorption(Vec3::new(
        0.55,
        0.12,
        0.015,
    ))
}

fn emerald_material() -> Material {
    Material::new(
        Vec3::new(0.02, 0.85, 0.10),
        Vec3::new(0.80, 1.0, 0.85),
        256.0,
    )
    .with_optics(1.57, 0.90)
    .with_absorption(Vec3::new(
        0.55, 
        0.04,
        0.45, 
    ))
}

fn main() {
    let width: u32 = 1200;
    let height: u32 = 700;
    let aspect_ratio = width as f32 / height as f32;

    let mut scene = Scene::new();

    scene.add_light(
        Vec3::new(-4.5, 5.5, 6.0),
        Vec3::splat(3.0),
    );

    scene.add_light(
        Vec3::new(4.5, 1.2, 5.5),
        Vec3::new(0.8, 0.95, 1.2),
    );


    let segments = 8;

    let diamond = make_gemstone(
        segments,
        diamond_material(),
        Mat4::from_translation(
            Vec3::new(-2.5, 0.0, 0.0),
        ),
    );

    let sapphire = make_gemstone(
        segments,
        sapphire_material(),
        Mat4::from_translation(
            Vec3::new(0.0, 0.0, 0.0),
        ),
    );

    let emerald = make_gemstone(
        segments,
        emerald_material(),
        Mat4::from_translation(
            Vec3::new(2.5, 0.0, 0.0),
        ),
    );

    scene.add(Box::new(diamond));
    scene.add(Box::new(sapphire));
    scene.add(Box::new(emerald));

    let floor_material = Material::new(
        Vec3::new(0.28, 0.29, 0.32),
        Vec3::splat(0.12),
        32.0,
    );

    scene.add(Box::new(Plane::new(
        Vec3::new(0.0, -1.1, 0.0),
        Vec3::Y,
        floor_material,
        Mat4::IDENTITY,
    )));

    fs::create_dir_all("renders")
    .expect("Could not create renders directory");

let views = [
    (
        "front",
        Vec3::new(0.0, 0.55, 8.5),
    ),
    (
        "three_quarter_right",
        Vec3::new(5.8, 1.0, 6.3),
    ),
    (
        "three_quarter_left",
        Vec3::new(-5.8, 1.0, 6.3),
    ),
    (
        "elevated",
        Vec3::new(0.0, 4.0, 7.5),
    ),
    (
        "low",
        Vec3::new(0.0, -0.5, 8.5),
    ),
];

for (view_name, camera_position) in views {
    let camera = Camera::new(
        camera_position,
        Vec3::new(0.0, -0.2, 0.0),
        Vec3::Y,
        32.0,
        aspect_ratio,
    );

    let mut film = Film::new(width, height);

    println!("Rendering {} view...", view_name);

    render(&camera, &mut film, &scene);

    let filename = format!(
        "renders/three_gemstones_{}.png",
        view_name
    );

    film.save_to_png(&filename)
        .expect("Could not save rendered image");
}

    println!("Saved three_gemstones.png");
}