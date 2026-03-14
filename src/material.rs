use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::texture::{SolidColor, Texture};
use glam::DVec3;
use rand::Rng;

pub type Color = DVec3;

// The core Material trait that all materials must implement.
pub trait Material: Send + Sync {
    fn scatter(&self, r_in: &Ray, rec: &HitRecord) -> Option<(Color, Ray)> {
        None
    }

    fn emitted(&self, _u: f64, _v: f64, _p: DVec3) -> Color {
        Color::new(0.0, 0.0, 0.0)
    }
}

// --- Lambertian (Matte) Material ---
pub struct Lambertian {
    albedo: Box<dyn Texture>,
}

impl Lambertian {
    pub fn new(albedo: Box<dyn Texture>) -> Self {
        Self { albedo }
    }

    pub fn from_color(c: Color) -> Self {
        Self {
            albedo: Box::new(SolidColor::new(c)),
        }
    }
}

impl Material for Lambertian {
    fn scatter(&self, r_in: &Ray, rec: &HitRecord) -> Option<(Color, Ray)> {
        let mut scatter_direction = rec.normal + random_unit_vector();

        // Catch degenerate scatter direction
        if scatter_direction.length_squared() < 1e-8 {
            scatter_direction = rec.normal;
        }

        let scattered = Ray::new(rec.p, scatter_direction, r_in.time);
        Some((self.albedo.value(rec.u, rec.v, rec.p), scattered))
    }
}

// --- Metal (Reflective) Material ---
pub struct Metal {
    albedo: Color,
    fuzz: f64,
}

impl Metal {
    pub fn new(albedo: Color, fuzz: f64) -> Self {
        Self {
            albedo,
            fuzz: fuzz.min(1.0),
        }
    }
}

impl Material for Metal {
    fn scatter(&self, r_in: &Ray, rec: &HitRecord) -> Option<(Color, Ray)> {
        let reflected = reflect(r_in.direction.normalize(), rec.normal);
        let scattered = Ray::new(
            rec.p,
            reflected + self.fuzz * random_unit_vector(),
            r_in.time,
        );

        // Absorb rays that reflect below the surface
        if scattered.direction.dot(rec.normal) > 0.0 {
            Some((self.albedo, scattered))
        } else {
            None
        }
    }
}

// --- Dielectric (Glass, Water, etc.) Material ---
pub struct Dielectric {
    // Index of Refraction
    ir: f64,
}

impl Dielectric {
    pub fn new(index_of_refraction: f64) -> Self {
        Self {
            ir: index_of_refraction,
        }
    }
}

impl Material for Dielectric {
    fn scatter(&self, r_in: &Ray, rec: &HitRecord) -> Option<(Color, Ray)> {
        // Dielectrics do not absorb light, so attenuation is always white.
        let attenuation = Color::new(1.0, 1.0, 1.0);
        let refraction_ratio = if rec.front_face {
            1.0 / self.ir
        } else {
            self.ir
        };

        let unit_direction = r_in.direction.normalize();
        let cos_theta = (-unit_direction).dot(rec.normal).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

        let cannot_refract = refraction_ratio * sin_theta > 1.0;
        let mut rng = rand::thread_rng();

        let direction =
            if cannot_refract || reflectance(cos_theta, refraction_ratio) > rng.gen::<f64>() {
                // Must reflect due to total internal reflection or Schlick's approximation
                reflect(unit_direction, rec.normal)
            } else {
                // Can refract
                refract(unit_direction, rec.normal, refraction_ratio)
            };

        let scattered = Ray::new(rec.p, direction, r_in.time);
        Some((attenuation, scattered))
    }
}

// --- Emissive Dielectric (Glowing Glass) Material ---
pub struct EmissiveDielectric {
    ir: f64,
    emit: Box<dyn Texture>,
}

impl EmissiveDielectric {
    pub fn new(ir: f64, emit: Box<dyn Texture>) -> Self {
        Self { ir, emit }
    }

    pub fn from_color(ir: f64, color: Color) -> Self {
        Self {
            ir,
            emit: Box::new(SolidColor::new(color)),
        }
    }
}

impl Material for EmissiveDielectric {
    fn scatter(&self, r_in: &Ray, rec: &HitRecord) -> Option<(Color, Ray)> {
        let attenuation = Color::new(1.0, 1.0, 1.0);
        let refraction_ratio = if rec.front_face {
            1.0 / self.ir
        } else {
            self.ir
        };

        let unit_direction = r_in.direction.normalize();
        let cos_theta = (-unit_direction).dot(rec.normal).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

        let cannot_refract = refraction_ratio * sin_theta > 1.0;
        let mut rng = rand::thread_rng();

        let direction =
            if cannot_refract || reflectance(cos_theta, refraction_ratio) > rng.gen::<f64>() {
                reflect(unit_direction, rec.normal)
            } else {
                refract(unit_direction, rec.normal, refraction_ratio)
            };

        let scattered = Ray::new(rec.p, direction, r_in.time);
        Some((attenuation, scattered))
    }

    fn emitted(&self, u: f64, v: f64, p: DVec3) -> Color {
        self.emit.value(u, v, p)
    }
}

// --- Utility Functions ---

// Helper for metal reflection
fn reflect(v: DVec3, n: DVec3) -> DVec3 {
    v - 2.0 * v.dot(n) * n
}

// Helper for dielectric refraction (Snell's Law)
fn refract(uv: DVec3, n: DVec3, etai_over_etat: f64) -> DVec3 {
    let cos_theta = (-uv).dot(n).min(1.0);
    let r_out_perp = etai_over_etat * (uv + cos_theta * n);
    let r_out_parallel = -(1.0 - r_out_perp.length_squared()).abs().sqrt() * n;
    r_out_perp + r_out_parallel
}

// Schlick's approximation for reflectance
fn reflectance(cosine: f64, ref_idx: f64) -> f64 {
    let r0 = ((1.0 - ref_idx) / (1.0 + ref_idx)).powi(2);
    r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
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

// --- Emissive (Light) Material ---
pub struct DiffuseLight {
    emit: Box<dyn Texture>,
}

impl DiffuseLight {
    pub fn new(emit: Box<dyn Texture>) -> Self {
        Self { emit }
    }

    pub fn from_color(c: Color) -> Self {
        Self {
            emit: Box::new(SolidColor::new(c)),
        }
    }
}

impl Material for DiffuseLight {
    fn emitted(&self, u: f64, v: f64, p: DVec3) -> Color {
        self.emit.value(u, v, p)
    }
}
