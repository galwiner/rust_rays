use crate::ray::Ray;
use glam::DVec3;

// Define Color as a DVec3 for RGB values.
pub type Color = DVec3;

// Represents the camera in the scene.
pub struct Camera {
    pub camera_center: DVec3,
    pub pixel00_loc: DVec3,
    pub pixel_delta_u: DVec3,
    pub pixel_delta_v: DVec3,
}

impl Camera {
    // Creates a new camera instance.
    pub fn new(image_width: u32, image_height: u32) -> Self {
        // Calculate the aspect ratio of the image.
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
        }
    }

    // Generates a ray for a given pixel coordinate (i, j).
    pub fn get_ray(&self, i: u32, j: u32) -> Ray {
        let pixel_center =
            self.pixel00_loc + (i as f64 * self.pixel_delta_u) + (j as f64 * self.pixel_delta_v);
        let ray_direction = pixel_center - self.camera_center;
        Ray::new(self.camera_center, ray_direction)
    }

    // Computes the color of a ray.
    pub fn ray_color(&self, r: &Ray) -> Color {
        let unit_direction = r.direction.normalize();
        let a = 0.5 * (unit_direction.y + 1.0);

        let white = Color::new(1.0, 1.0, 1.0);
        let blue = Color::new(0.5, 0.7, 1.0);

        (1.0 - a) * white + a * blue
    }
}
