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

use std::sync::Arc;
use glam::{Mat4, Vec3};
use camera::Camera;
use film::Film;
use material::Material;
use render::render;
use scene::Scene;
use sphere::Sphere;
use texture::Texture;

fn next_rand(seed: &mut u64) -> f32 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    ((*seed >> 32) as u32 as f32) / (u32::MAX as f32)
}

fn main() {
    let width: u32 = 1024;
    let height: u32 = 576;
    let aspect_ratio = width as f32 / height as f32;

    let earth_texture = Arc::new(
        Texture::load("earth-map.jpg")
            .or_else(|_| Texture::load("earth-map.jpg"))
            .expect("Could not load earth-map.jpg"),
    );

    let mut earth_scene = Scene::new();

    earth_scene.add_light(
        Vec3::new(-6.0, 3.5, 5.0),
        Vec3::new(1.3, 1.3, 1.25),
    );

    let earth_material = Material::with_texture(
        Vec3::ONE,
        Vec3::new(0.15, 0.15, 0.15),
        32.0,
        earth_texture,
    );


    let earth_transform = Mat4::from_rotation_z((-12.0_f32).to_radians())
        * Mat4::from_rotation_x((10.0_f32).to_radians())
        * Mat4::from_rotation_y((-10.0_f32).to_radians());

    earth_scene.add(Box::new(Sphere::new(
        Vec3::ZERO,
        1.0,
        earth_material,
        earth_transform,
    )));

    let mut seed: u64 = 42;
    let num_stars = 300;
    for _ in 0..num_stars {
        let x = (next_rand(&mut seed) * 2.0 - 1.0) * 9.5;
        let y = (next_rand(&mut seed) * 2.0 - 1.0) * 5.5;
        let z = -6.0 - next_rand(&mut seed) * 6.0;
        let radius = 0.008 + next_rand(&mut seed) * 0.020;

        let brightness = 7.0 + next_rand(&mut seed) * 5.0;
        let star_material = Material::new(
            Vec3::splat(brightness),
            Vec3::ZERO,
            1.0,
        );

        earth_scene.add(Box::new(Sphere::new(
            Vec3::new(x, y, z),
            radius,
            star_material,
            Mat4::IDENTITY,
        )));
    }

    let camera = Camera::new(
        Vec3::new(0.0, 0.3, 3.6),
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        40.0,
        aspect_ratio,
    );

    let mut film = Film::new(width, height);
    println!("Rendering Earth scene...");
    render(&camera, &mut film, &earth_scene);
    film.save_to_png("earth_scene.png").unwrap();
    println!("Finished rendering earth schene");
}