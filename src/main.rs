use glam::DVec3;
use std::io::{self, Write};

mod camera;
mod ray;
use camera::{Camera, Color};
use ray::Ray;

fn hit_sphere(center: DVec3, radius: f64, r: &Ray) -> f64 {
    let oc = r.origin - center;
    let a = r.direction.length_squared();
    let b = 2.0 * oc.dot(r.direction);
    let c = oc.length_squared() - radius * radius;
    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        -1.0
    } else {
        (-b - discriminant.sqrt()) / (2.0 * a)
    }
}

fn ray_color(r: &Ray) -> Color {
    let t = hit_sphere(DVec3::new(0.0, 0.0, -1.0), 0.5, r);
    if t > 0.0 {
        let n = (r.at(t) - DVec3::new(0.0, 0.0, -1.0)).normalize();
        return 0.5 * Color::new(n.x + 1.0, n.y + 1.0, n.z + 1.0);
    }

    let unit_direction = r.direction.normalize();
    let a = 0.5 * (unit_direction.y + 1.0);

    let white = Color::new(1.0, 1.0, 1.0);
    let blue = Color::new(0.5, 0.7, 1.0);

    (1.0 - a) * white + a * blue
}

fn main() {
    // Image dimensions
    let aspect_ratio = 16.0 / 9.0;
    let image_width: u32 = 800;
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

            let pixel_color = ray_color(&r);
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
