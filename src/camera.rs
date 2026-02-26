use crate::hittable::Hittable;
use crate::ray::Ray;
use glam::DVec3;
use rand::Rng;

// Define Color as a DVec3 for RGB values.
pub type Color = DVec3;

// Represents the camera in the scene.
pub struct Camera {
    camera_center: DVec3,
    pixel00_loc: DVec3,
    pixel_delta_u: DVec3,
    pixel_delta_v: DVec3,
    image_width: u32,
    image_height: u32,
    samples_per_pixel: u32,
    max_depth: u32,
}

impl Camera {
    // Creates a new camera instance.
    pub fn new(
        image_width: u32,
        image_height: u32,
        samples_per_pixel: u32,
        max_depth: u32,
    ) -> Self {
        let aspect_ratio = image_width as f64 / image_height as f64;

        // Camera properties
        let focal_length = 1.0;
        let viewport_height = 2.0;
        let viewport_width = viewport_height * aspect_ratio;
        let camera_center = DVec3::new(0.0, 0.0, 0.0);

        // Calculate the vectors across the horizontal and down the vertical viewport edges.
        let viewport_u = DVec3::new(viewport_width, 0.0, 0.0);
        let viewport_v = DVec3::new(0.0, -viewport_height, 0.0);

        // Calculate the horizontal and vertical delta vectors from pixel to pixel.
        let pixel_delta_u = viewport_u / image_width as f64;
        let pixel_delta_v = viewport_v / image_height as f64;

        // Calculate the location of the upper left pixel.
        let viewport_upper_left = camera_center
            - DVec3::new(0.0, 0.0, focal_length)
            - (viewport_u / 2.0)
            - (viewport_v / 2.0);

        let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

        Self {
            camera_center,
            pixel00_loc,
            pixel_delta_u,
            pixel_delta_v,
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

        for j in 0..self.image_height {
            eprint!("\rScanlines remaining: {} ", self.image_height - j);
            for i in 0..self.image_width {
                let mut pixel_color = Color::new(0.0, 0.0, 0.0);
                for _ in 0..self.samples_per_pixel {
                    let r = self.get_ray(i, j);
                    pixel_color += ray_color(&r, world, self.max_depth);
                }
                let color_bytes = write_color(pixel_color, self.samples_per_pixel);
                buffer.extend_from_slice(&color_bytes);
            }
        }
        eprintln!("\rDone.                 ");
        buffer
    }

    // Construct a camera ray originating from the camera center and directed at a randomly
    // sampled point around the pixel location i, j.
    fn get_ray(&self, i: u32, j: u32) -> Ray {
        let offset = self.sample_square();
        let pixel_sample = self.pixel00_loc
            + ((i as f64 + offset.x) * self.pixel_delta_u)
            + ((j as f64 + offset.y) * self.pixel_delta_v);

        let ray_origin = self.camera_center;
        let ray_direction = pixel_sample - ray_origin;

        Ray::new(ray_origin, ray_direction)
    }

    // Returns the vector to a random point in the [-.5,-.5]-[+.5,+.5] unit square.
    fn sample_square(&self) -> DVec3 {
        let mut rng = rand::thread_rng();
        DVec3::new(rng.gen::<f64>() - 0.5, rng.gen::<f64>() - 0.5, 0.0)
    }

    // Returns the vector to a random point in the unit circle of radius 0.5.
    #[allow(dead_code)]
    fn sample_circle(&self) -> DVec3 {
        let mut rng = rand::thread_rng();
        loop {
            let p = DVec3::new(rng.gen::<f64>() - 0.5, rng.gen::<f64>() - 0.5, 0.0);
            if p.length_squared() < 0.25 {
                return p;
            }
        }
    }
}

// Computes the color of a ray with Lambertian reflection.
fn ray_color(r: &Ray, world: &dyn Hittable, depth: u32) -> Color {
    // If we've exceeded the ray bounce limit, no more light is gathered.
    if depth <= 0 {
        return Color::new(0.0, 0.0, 0.0);
    }

    // Use a small t_min (0.001) to avoid "shadow acne"
    if let Some(rec) = world.hit(r, 0.001, f64::INFINITY) {
        // --- LAMBERTIAN REFLECTION ---
        // This is the more physically accurate Lambertian model.
        let direction = random_on_hemisphere(&rec.normal);

        // --- SIMPLE DIFFUSE REFLECTION (Commented Out) ---
        // This is the simpler model we used before. To switch back,
        // comment out the line above and uncomment the one below.
        // let direction = rec.normal + random_unit_vector();

        let scattered_ray = Ray::new(rec.p, direction);
        return 0.5 * ray_color(&scattered_ray, world, depth - 1);
    }

    // If the ray hits nothing, return the background color.
    let unit_direction = r.direction.normalize();
    let a = 0.5 * (unit_direction.y + 1.0);

    let white = Color::new(1.0, 1.0, 1.0);
    let blue = Color::new(0.5, 0.7, 1.0);

    (1.0 - a) * white + a * blue
}

fn random_in_unit_sphere() -> DVec3 {
    let mut rng = rand::thread_rng();
    loop {
        let p = DVec3::new(
            rng.gen_range(-1.0..1.0),
            rng.gen_range(-1.0..1.0),
            rng.gen_range(-1.0..1.0),
        );
        if p.length_squared() < 1.0 {
            return p;
        }
    }
}

fn random_unit_vector() -> DVec3 {
    random_in_unit_sphere().normalize()
}

// Generates a random vector on the hemisphere aligned with the given normal.
fn random_on_hemisphere(normal: &DVec3) -> DVec3 {
    let on_unit_sphere = random_unit_vector();
    // If the random vector is in the same hemisphere as the normal, use it. Otherwise, invert it.
    if on_unit_sphere.dot(*normal) > 0.0 {
        on_unit_sphere
    } else {
        -on_unit_sphere
    }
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
