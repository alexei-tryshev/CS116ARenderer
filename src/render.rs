use glam::Vec3;

use crate::camera::Camera;
use crate::film::Film;
use crate::material::calculate_lighting;
use crate::ray::Ray;
use crate::scene::Scene;

const EPSILON: f32 = 0.001;
const MAX_DEPTH: u32 = 6;

pub fn render(
    camera: &Camera,
    film: &mut Film,
    scene: &Scene,
) {
    let width = film.width;
    let height = film.height;

    for y in 0..height {
        for x in 0..width {
            let s =
                x as f32 / (width as f32 - 1.0);

            let t =
                (height - 1 - y) as f32
                / (height as f32 - 1.0);

            let ray = camera.get_ray(s, t);
            let color =
                trace_ray(&ray, scene, MAX_DEPTH);

            let r =
                (color.x.clamp(0.0, 1.0) * 255.0)
                    as u8;

            let g =
                (color.y.clamp(0.0, 1.0) * 255.0)
                    as u8;

            let b =
                (color.z.clamp(0.0, 1.0) * 255.0)
                    as u8;

            film.set_pixel(x, y, [r, g, b]);
        }
    }
}

fn trace_ray(
    ray: &Ray,
    scene: &Scene,
    depth: u32,
) -> Vec3 {
    if depth == 0 {
        return Vec3::ZERO;
    }

    let Some(hit) =
        scene.hit(ray, EPSILON, f32::MAX)
    else {
        return Vec3::new(
            0.025,
            0.03,
            0.045,
        );
    };

    let mut light_info =
        Vec::with_capacity(scene.lights.len());

    for &(light_pos, light_color) in &scene.lights {
        let to_light =
            light_pos - hit.point;

        let distance_to_light =
            to_light.length();

        let light_direction =
            to_light.normalize();

        let shadow_ray = Ray::new(
            hit.point
                + hit.normal.normalize() * EPSILON,
            light_direction,
        );

        let is_shadowed =
            scene
                .hit(
                    &shadow_ray,
                    EPSILON,
                    distance_to_light,
                )
                .is_some();

        light_info.push((
            light_pos,
            light_color,
            is_shadowed,
        ));
    }

    let direct_color = calculate_lighting(
        &hit.material,
        hit.point,
        hit.normal,
        hit.uv,
        ray.get_origin(),
        &light_info,
    );

    let incident =
        ray.get_direction().normalize();

    let outward_normal =
        hit.normal.normalize();

    let entering =
        incident.dot(outward_normal) < 0.0;

    let surface_normal = if entering {
        outward_normal
    } else {
        -outward_normal
    };

    let n1 = if entering {
        1.0
    } else {
        hit.material.ior
    };

    let n2 = if entering {
        hit.material.ior
    } else {
        1.0
    };

    let cos_i = (-incident)
        .dot(surface_normal)
        .clamp(0.0, 1.0);

    let refracted_direction =
        refract_direction(
            incident,
            surface_normal,
            n1,
            n2,
        );

    let fresnel =
        match refracted_direction {
            Some(_) => schlick(cos_i, n1, n2),
            None => 1.0,
        };

    let transmission =
        hit.material.transmission;

    let local_weight =
        (1.0 - fresnel) * (1.0 - transmission);

    let mut color =
        direct_color * local_weight;

    // Reflection.
    let reflected_direction = (
        incident
            - 2.0
                * incident.dot(surface_normal)
                * surface_normal
    )
    .normalize();

    let reflected_ray = Ray::new(
        hit.point + surface_normal * EPSILON,
        reflected_direction,
    );

    color += trace_ray(
        &reflected_ray,
        scene,
        depth - 1,
    ) * fresnel;

    // Refraction.
    if let Some(direction) =
        refracted_direction
    {
        let refracted_ray = Ray::new(
            hit.point - surface_normal * EPSILON,
            direction,
        );

        let refraction_weight =
            (1.0 - fresnel) * transmission;

        color += trace_ray(
            &refracted_ray,
            scene,
            depth - 1,
        ) * refraction_weight;
    }

    // Beer-Lambert absorption.
    //
    // When a refracted ray exits the gemstone,
    // hit.t represents the distance traveled
    // through the gemstone.
    if !entering {
        let traveled_distance =
            hit.t * ray.get_direction().length();

        let attenuation =
            beer_lambert(
                hit.material.absorption,
                traveled_distance,
            );

        color *= attenuation;
    }

    color
}

fn beer_lambert(
    absorption: Vec3,
    distance: f32,
) -> Vec3 {
    let distance = distance.max(0.0);

    Vec3::new(
        (-absorption.x * distance).exp(),
        (-absorption.y * distance).exp(),
        (-absorption.z * distance).exp(),
    )
}

fn refract_direction(
    incident: Vec3,
    normal: Vec3,
    n1: f32,
    n2: f32,
) -> Option<Vec3> {
    let eta = n1 / n2;

    let cos_i = (-incident)
        .dot(normal)
        .clamp(0.0, 1.0);

    let sin_squared_t =
        eta * eta * (1.0 - cos_i * cos_i);

    if sin_squared_t > 1.0 {
        return None;
    }

    let cos_t =
        (1.0 - sin_squared_t).sqrt();

    let direction =
        eta * incident
        + (eta * cos_i - cos_t) * normal;

    Some(direction.normalize())
}

fn schlick(
    cos_i: f32,
    n1: f32,
    n2: f32,
) -> f32 {
    let r0 =
        ((n1 - n2) / (n1 + n2)).powi(2);

    r0 + (1.0 - r0)
        * (1.0 - cos_i).powi(5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beer_lambert_absorbs_each_channel() {
        let attenuation = beer_lambert(
            Vec3::new(1.0, 0.0, 2.0),
            1.0,
        );

        assert!(
            (attenuation.x - (-1.0_f32).exp())
                .abs()
                < 1e-6
        );

        assert!(
            (attenuation.y - 1.0).abs()
                < 1e-6
        );

        assert!(
            (attenuation.z - (-2.0_f32).exp())
                .abs()
                < 1e-6
        );
    }

    #[test]
    fn detects_total_internal_reflection() {
        let incident =
            Vec3::new(0.8660254, 0.5, 0.0)
                .normalize();

        let normal =
            Vec3::new(0.0, -1.0, 0.0);

        let result =
            refract_direction(
                incident,
                normal,
                1.5,
                1.0,
            );

        assert!(result.is_none());
    }
}