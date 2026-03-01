use crate::camera::Camera;
use crate::hittable_list::HittableList;
use crate::material::{Dielectric, Lambertian, Metal};
use crate::sphere::Sphere;
use crate::texture::CheckerTexture;
use glam::DVec3;
use rand::Rng;

pub fn random_scene(
    aspect_ratio: f64,
    image_width: u32,
    image_height: u32,
    samples_per_pixel: u32,
    max_depth: u32,
) -> (HittableList, Camera) {
    let mut world = HittableList::new();
    let mut rng = rand::thread_rng();

    let checker = CheckerTexture::from_colors(
        0.32,
        DVec3::new(0.2, 0.3, 0.1),
        DVec3::new(0.9, 0.9, 0.9),
    );
    let ground_material = Lambertian::new(Box::new(checker));
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));

    for a in -11..11 {
        for b in -11..11 {
            let choose_mat: f64 = rng.gen();
            let center = DVec3::new(
                a as f64 + 0.9 * rng.gen::<f64>(),
                0.2,
                b as f64 + 0.9 * rng.gen::<f64>(),
            );

            if (center - DVec3::new(4.0, 0.2, 0.0)).length() > 0.9 {
                if choose_mat < 0.8 {
                    // Diffuse
                    let albedo = DVec3::new(rng.gen(), rng.gen(), rng.gen())
                        * DVec3::new(rng.gen(), rng.gen(), rng.gen());
                    let center2 = center + DVec3::new(0.0, rng.gen_range(0.0..0.5), 0.0);
                    world.add(Box::new(Sphere::new_moving(
                        center,
                        center2,
                        0.2,
                        Lambertian::from_color(albedo),
                    )));
                } else if choose_mat < 0.95 {
                    // Metal
                    let albedo = DVec3::new(
                        rng.gen_range(0.5..1.0),
                        rng.gen_range(0.5..1.0),
                        rng.gen_range(0.5..1.0),
                    );
                    let fuzz = rng.gen_range(0.0..0.5);
                    world.add(Box::new(Sphere::new(center, 0.2, Metal::new(albedo, fuzz))));
                } else {
                    // Glass
                    world.add(Box::new(Sphere::new(center, 0.2, Dielectric::new(1.5))));
                }
            }
        }
    }

    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, 1.0, 0.0),
        1.0,
        Dielectric::new(1.5),
    )));
    world.add(Box::new(Sphere::new(
        DVec3::new(-4.0, 1.0, 0.0),
        1.0,
        Lambertian::from_color(DVec3::new(0.4, 0.2, 0.1)),
    )));
    world.add(Box::new(Sphere::new(
        DVec3::new(4.0, 1.0, 0.0),
        1.0,
        Metal::new(DVec3::new(0.7, 0.6, 0.5), 0.0),
    )));

    let cam = Camera::new(
        DVec3::new(13.0, 2.0, 3.0),
        DVec3::new(0.0, 0.0, 0.0),
        DVec3::new(0.0, 1.0, 0.0),
        20.0,
        aspect_ratio,
        0.1,
        10.0,
        image_width,
        image_height,
        samples_per_pixel,
        max_depth,
    );

    (world, cam)
}

pub fn two_spheres(
    aspect_ratio: f64,
    image_width: u32,
    image_height: u32,
    samples_per_pixel: u32,
    max_depth: u32,
) -> (HittableList, Camera) {
    let mut world = HittableList::new();

    let checker1 = CheckerTexture::from_colors(
        0.32,
        DVec3::new(0.2, 0.3, 0.1),
        DVec3::new(0.9, 0.9, 0.9),
    );
    let checker2 = CheckerTexture::from_colors(
        0.32,
        DVec3::new(0.2, 0.3, 0.1),
        DVec3::new(0.9, 0.9, 0.9),
    );

    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, -10.0, 0.0),
        10.0,
        Lambertian::new(Box::new(checker1)),
    )));
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, 10.0, 0.0),
        10.0,
        Lambertian::new(Box::new(checker2)),
    )));

    let cam = Camera::new(
        DVec3::new(13.0, 2.0, 3.0),
        DVec3::new(0.0, 0.0, 0.0),
        DVec3::new(0.0, 1.0, 0.0),
        20.0,
        aspect_ratio,
        0.0,
        10.0,
        image_width,
        image_height,
        samples_per_pixel,
        max_depth,
    );

    (world, cam)
}
