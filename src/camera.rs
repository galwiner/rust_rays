use crate::hittable::Hittable;

use crate::ray::Ray;
use glam::DVec3;
use rand::Rng;

pub type Color = DVec3;

// Represents a fully configurable camera with depth of field.
pub struct Camera {
    origin: DVec3,
    lower_left_corner: DVec3,
    horizontal: DVec3,
    vertical: DVec3,
    u: DVec3,
    v: DVec3,
    lens_radius: f64,
    image_width: u32,
    image_height: u32,
    samples_per_pixel: u32,
    max_depth: u32,
}

impl Camera {
    /// Creates a new, configurable camera.
    pub fn new(
        lookfrom: DVec3,
        lookat: DVec3,
        vup: DVec3,
        vfov: f64, // vertical field-of-view in degrees
        aspect_ratio: f64,
        aperture: f64,
        focus_dist: f64,
        image_width: u32,
        image_height: u32,
        samples_per_pixel: u32,
        max_depth: u32,
    ) -> Self {
        let theta = vfov.to_radians();
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h;
        let viewport_width = aspect_ratio * viewport_height;

        // Create an orthonormal basis for the camera's orientation
        let w = (lookfrom - lookat).normalize();
        let u = vup.cross(w).normalize();
        let v = w.cross(u);

        let origin = lookfrom;
        let horizontal = focus_dist * viewport_width * u;
        let vertical = focus_dist * viewport_height * v;
        let lower_left_corner = origin - horizontal / 2.0 - vertical / 2.0 - focus_dist * w;

        let lens_radius = aperture / 2.0;

        Self {
            origin,
            lower_left_corner,
            horizontal,
            vertical,
            u,
            v,
            lens_radius,
            image_width,
            image_height,
            samples_per_pixel,
            max_depth,
        }
    }

    // Renders the scene and returns the image data as a Vec<u8>.
    pub fn render(&self, world: &dyn Hittable) -> Vec<u8> {
        let mut buffer =
            format!("P3\n{} {}\n255\n", self.image_width, self.image_height).into_bytes();

        for j in (0..self.image_height).rev() {
            eprint!("\rScanlines remaining: {} ", j);
            for i in 0..self.image_width {
                let mut pixel_color = Color::new(0.0, 0.0, 0.0);
                for _ in 0..self.samples_per_pixel {
                    let u = (i as f64 + rand::random::<f64>()) / (self.image_width - 1) as f64;
                    let v = (j as f64 + rand::random::<f64>()) / (self.image_height - 1) as f64;
                    let r = self.get_ray(u, v);
                    pixel_color += ray_color(&r, world, self.max_depth);
                }
                let color_bytes = write_color(pixel_color, self.samples_per_pixel);
                buffer.extend_from_slice(&color_bytes);
            }
        }
        eprintln!("\nDone.                 ");
        buffer
    }

    // Gets a ray from the camera for a given viewport coordinate (s, t).
    fn get_ray(&self, s: f64, t: f64) -> Ray {
        let rd = self.lens_radius * random_in_unit_disk();
        let offset = self.u * rd.x + self.v * rd.y;

        Ray::new(
            self.origin + offset,
            self.lower_left_corner + s * self.horizontal + t * self.vertical - self.origin - offset,
        )
    }
}

/// Computes the color of a ray.
/// This function uses recursion to simulate light bouncing between surfaces.
fn ray_color(r: &Ray, world: &dyn Hittable, depth: u32) -> Color {
    // If we've exceeded the ray bounce limit, no more light is gathered.
    if depth <= 0 {
        return Color::new(0.0, 0.0, 0.0);
    }

    // Use a small t_min (0.001) to avoid "shadow acne"
    if let Some(rec) = world.hit(r, 0.001, f64::INFINITY) {
        // Defer scattering logic to the material of the object we hit.
        if let Some((attenuation, scattered)) = rec.mat.scatter(r, &rec) {
            // Recursively call ray_color with the new scattered ray and apply attenuation.
            return attenuation * ray_color(&scattered, world, depth - 1);
        }
        // If the material absorbs the ray (scatter returns None), the color is black.
        return Color::new(0.0, 0.0, 0.0);
    }

    // If the ray hits nothing, return the background color.
    let unit_direction = r.direction.normalize();
    let a = 0.5 * (unit_direction.y + 1.0);

    let white = Color::new(1.0, 1.0, 1.0);
    let blue = Color::new(0.5, 0.7, 1.0);

    (1.0 - a) * white + a * blue
}

// Returns the byte representation of a single pixel's color.
fn write_color(pixel_color: Color, samples_per_pixel: u32) -> Vec<u8> {
    let scale = 1.0 / samples_per_pixel as f64;
    let scaled_color = pixel_color * scale;

    // Apply a simple gamma correction (gamma = 2.0)
    let r = scaled_color.x.sqrt();
    let g = scaled_color.y.sqrt();
    let b = scaled_color.z.sqrt();

    // Clamp values to the expected [0, 255] range
    let ir = (256.0 * r.clamp(0.0, 0.999)) as i32;
    let ig = (256.0 * g.clamp(0.0, 0.999)) as i32;
    let ib = (256.0 * b.clamp(0.0, 0.999)) as i32;

    format!("{} {} {}\n", ir, ig, ib).into_bytes()
}

// Generates a random vector inside a unit disk (for depth of field).
fn random_in_unit_disk() -> DVec3 {
    let mut rng = rand::thread_rng();
    loop {
        let p = DVec3::new(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0), 0.0);
        if p.length_squared() < 1.0 {
            return p;
        }
    }
}
