use crate::camera::Camera;
use crate::film::Film;
use crate::scene::Scene;
use crate::material::calculate_lighting;
use crate::ray::Ray;

pub fn render(camera: &Camera, film: &mut Film, scene: &Scene) {
    let width = film.width;
    let height = film.height;
    let bg_color = [0, 0, 0];

    for y in 0..height {
        for x in 0..width {
            let s = x as f32 / (width as f32 - 1.0);
            let t = (height - 1 - y) as f32 / (height as f32 - 1.0);
            let ray = camera.get_ray(s, t);

            if let Some(hit) = scene.hit(&ray, 0.001, f32::MAX) {
                let mut light_info = Vec::new();
                for &(light_pos, light_color) in &scene.lights {
                    let light_dir_unnormalized = light_pos - hit.point;
                    let dist_to_light = light_dir_unnormalized.length();
                    let light_dir = light_dir_unnormalized.normalize();

                    let shadow_ray = Ray::new(hit.point + hit.normal * 0.001, light_dir);
                    let is_shadowed = scene.hit(&shadow_ray, 0.001, dist_to_light).is_some();
                    light_info.push((light_pos, light_color, is_shadowed));
                }

                let shaded_color_vec = calculate_lighting(
                    &hit.material,
                    hit.point,
                    hit.normal,
                    hit.uv,
                    ray.get_origin(),
                    &light_info,
                );

                let r = (shaded_color_vec.x.clamp(0.0, 1.0) * 255.0) as u8;
                let g = (shaded_color_vec.y.clamp(0.0, 1.0) * 255.0) as u8;
                let b = (shaded_color_vec.z.clamp(0.0, 1.0) * 255.0) as u8;
                film.set_pixel(x, y, [r, g, b]);
            } else {
                film.set_pixel(x, y, bg_color);
            }
        }
    }
}