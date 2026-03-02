use crate::perlin::Perlin;
use glam::DVec3;

pub type Color = DVec3;

pub trait Texture: Send + Sync {
    fn value(&self, u: f64, v: f64, p: DVec3) -> Color;
}

pub struct SolidColor {
    color_value: Color,
}

impl SolidColor {
    pub fn new(c: Color) -> Self {
        Self { color_value: c }
    }
}

impl Texture for SolidColor {
    fn value(&self, _u: f64, _v: f64, _p: DVec3) -> Color {
        self.color_value
    }
}

pub struct CheckerTexture {
    inv_scale: f64,
    even: Box<dyn Texture>,
    odd: Box<dyn Texture>,
}

impl CheckerTexture {
    pub fn new(scale: f64, even: Box<dyn Texture>, odd: Box<dyn Texture>) -> Self {
        Self {
            inv_scale: 1.0 / scale,
            even,
            odd,
        }
    }

    pub fn from_colors(scale: f64, c1: Color, c2: Color) -> Self {
        Self {
            inv_scale: 1.0 / scale,
            even: Box::new(SolidColor::new(c1)),
            odd: Box::new(SolidColor::new(c2)),
        }
    }
}

impl Texture for CheckerTexture {
    fn value(&self, u: f64, v: f64, p: DVec3) -> Color {
        let x_int = (self.inv_scale * p.x).floor() as i32;
        let y_int = (self.inv_scale * p.y).floor() as i32;
        let z_int = (self.inv_scale * p.z).floor() as i32;

        let is_even = (x_int + y_int + z_int) % 2 == 0;

        if is_even {
            self.even.value(u, v, p)
        } else {
            self.odd.value(u, v, p)
        }
    }
}

use image::{DynamicImage, GenericImageView};
use std::path::Path;

pub struct ImageTexture {
    image: Option<DynamicImage>,
}

impl ImageTexture {
    pub fn new(filename: &str) -> Self {
        let img = image::open(Path::new(filename)).ok();
        Self { image: img }
    }
}

impl Texture for ImageTexture {
    fn value(&self, mut u: f64, mut v: f64, _p: DVec3) -> Color {
        if let Some(ref img) = self.image {
            u = u.clamp(0.0, 1.0);
            v = 1.0 - v.clamp(0.0, 1.0); // Flip V to image coordinates

            let mut i = (u * img.width() as f64) as u32;
            let mut j = (v * img.height() as f64) as u32;

            if i >= img.width() {
                i = img.width() - 1;
            }
            if j >= img.height() {
                j = img.height() - 1;
            }

            let pixel = img.get_pixel(i, j);
            let color_scale = 1.0 / 255.0;

            DVec3::new(
                pixel[0] as f64 * color_scale,
                pixel[1] as f64 * color_scale,
                pixel[2] as f64 * color_scale,
            )
        } else {
            Color::new(0.0, 1.0, 1.0)
        }
    }
}

pub struct NoiseTexture {
    noise: Perlin,
    scale: f64,
}

impl NoiseTexture {
    pub fn new(scale: f64) -> Self {
        Self {
            noise: Perlin::new(),
            scale,
        }
    }
}

impl Texture for NoiseTexture {
    fn value(&self, _u: f64, _v: f64, p: DVec3) -> Color {
        let s = self.scale * p.z + 10.0 * self.noise.turb(p, 7);
        Color::new(1.0, 1.0, 1.0) * 0.5 * (1.0 + s.sin())
    }
}
