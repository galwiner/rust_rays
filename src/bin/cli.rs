use glam::DVec3;
use rand::Rng;
use rust_rays::{
    camera::Camera,
    hittable_list::HittableList,
    material::{Dielectric, Lambertian, Metal},
    sphere::Sphere,
};
use std::io::{self, Write};
use std::time::Instant;

fn main() {
    // Image
    let aspect_ratio = 16.0 / 9.0;
    let image_width: u32 = 1200;
    let image_height = ((image_width as f64 / aspect_ratio) as u32).max(1);
    let samples_per_pixel = 100;
    let max_depth = 10;

    // World
    let mut world = HittableList::new();
    let mut rng = rand::thread_rng();

    // Add the large ground sphere
    let ground_material = Lambertian::new(DVec3::new(0.5, 0.5, 0.5));
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));

    // Add many small, random spheres
    for a in -5..5 {
        for b in -5..5 {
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
                    let sphere = Sphere::new_moving(center, center2, 0.2, Lambertian::new(albedo));
                    world.add(Box::new(sphere));
                } else if choose_mat < 0.95 {
                    // Metal
                    let albedo = DVec3::new(
                        rng.gen_range(0.5..1.0),
                        rng.gen_range(0.5..1.0),
                        rng.gen_range(0.5..1.0),
                    );
                    let fuzz = rng.gen_range(0.0..0.5);
                    let sphere = Sphere::new(center, 0.2, Metal::new(albedo, fuzz));
                    world.add(Box::new(sphere));
                } else {
                    // Glass
                    let sphere = Sphere::new(center, 0.2, Dielectric::new(1.5));
                    world.add(Box::new(sphere));
                }
            }
        }
    }

    // Add three large, central spheres
    let material1 = Dielectric::new(1.5);
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, 1.0, 0.0),
        1.0,
        material1,
    )));

    let material2 = Lambertian::new(DVec3::new(0.4, 0.2, 0.1));
    world.add(Box::new(Sphere::new(
        DVec3::new(-4.0, 1.0, 0.0),
        1.0,
        material2,
    )));

    let material3 = Metal::new(DVec3::new(0.7, 0.6, 0.5), 0.0);
    world.add(Box::new(Sphere::new(
        DVec3::new(4.0, 1.0, 0.0),
        1.0,
        material3,
    )));

    // Camera setup for depth of field
    let lookfrom = DVec3::new(13.0, 2.0, 3.0);
    let lookat = DVec3::new(0.0, 0.0, 0.0);
    let vup = DVec3::new(0.0, 1.0, 0.0);
    let dist_to_focus = 10.0;
    let aperture = 0.1;

    let cam = Camera::new(
        lookfrom,
        lookat,
        vup,
        20.0,
        aspect_ratio,
        aperture,
        dist_to_focus,
        image_width,
        image_height,
        samples_per_pixel,
        max_depth,
    );

    // Render
    eprintln!("Rendering final random scene with depth of field...");
    let start = Instant::now();
    let bvh = rust_rays::bvh::BvhNode::build(world.into_objects(), 0.0, 1.0);
    let image_bytes = cam.render(&*bvh);
    let duration = start.elapsed();

    io::stdout().write_all(&image_bytes).unwrap();
    eprintln!("\nRender finished in: {:?}", duration);
}
