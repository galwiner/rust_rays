use std::io::{self, Write};

mod camera;
mod ray;
use camera::{Camera, Color};
use ray::Ray;

fn main() {
    // Image dimensions
    let aspect_ratio = 16.0 / 9.0;
    let image_width: u32 = 400;
    // Ensure image_height is at least 1.
    let image_height = ((image_width as f64 / aspect_ratio) as u32).max(1);

    // Camera
    let cam = Camera::new(image_width, image_height);

    // Render
    println!("P3\n{} {}\n255", image_width, image_height);

    for j in 0..image_height {
        // Progress indicator
        eprint!("\rScanlines remaining: {} ", image_height - j);
        io::stderr().flush().unwrap();

        for i in 0..image_width {
            let pixel_center =
                cam.pixel00_loc + (i as f64 * cam.pixel_delta_u) + (j as f64 * cam.pixel_delta_v);
            let ray_direction = pixel_center - cam.camera_center;
            let r = Ray::new(cam.camera_center, ray_direction);

            let pixel_color = cam.ray_color(&r);
            write_color(pixel_color);
        }
    }

    eprintln!("\rDone.                 ");
}

// Helper function to write a single pixel's color to stdout.
fn write_color(pixel_color: Color) {
    let scaled_color = 255.999 * pixel_color;
    println!(
        "{} {} {}",
        scaled_color.x as i32, scaled_color.y as i32, scaled_color.z as i32
    );
}
