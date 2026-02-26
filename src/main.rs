use glam::DVec3;
use rand::Rng;
use rust_rays::{camera::Camera, hittable_list::HittableList, sphere::Sphere};
use std::io::{self, Write};
use std::time::Instant;

fn main() {
    // Image
    let aspect_ratio = 16.0 / 9.0;
    let image_width: u32 = 800;
    let image_height = ((image_width as f64 / aspect_ratio) as u32).max(1);
    let samples_per_pixel = 100;
    let max_depth = 50;

    // World
    let mut world = HittableList::new();
    // Ground sphere
    world.add(Box::new(Sphere::new(DVec3::new(0.0, -100.5, -1.0), 100.0)));

    let mut rng = rand::thread_rng();
    for _ in 0..10 {
        let radius = rng.gen_range(0.1..0.5);
        let center = DVec3::new(
            rng.gen_range(-1.0..1.0),
            radius - 0.5,
            rng.gen_range(-2.0..-1.0),
        );
        world.add(Box::new(Sphere::new(center, radius)));
    }

    // Camera
    let cam = Camera::new(image_width, image_height, samples_per_pixel, max_depth);

    // Render
    let start = Instant::now();
    let image_bytes = cam.render(&world);
    let duration = start.elapsed();

    io::stdout().write_all(&image_bytes).unwrap();
    eprintln!("Render finished in: {:?}", duration);
}
