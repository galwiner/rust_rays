use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use glam::DVec3;

/// A sphere object that can be placed in the scene.
/// It is generic over any type `M` that implements the `Material` trait.
pub struct Sphere<M: Material> {
    center: DVec3,
    center_vec: DVec3,
    radius: f64,
    mat: M,
}

impl<M: Material> Sphere<M> {
    /// Creates a new static sphere.
    ///
    // # Arguments
    /// * `center` - The center point of the sphere.
    /// * `radius` - The radius of the sphere.
    /// * `mat` - The material of the sphere.
    pub fn new(center: DVec3, radius: f64, mat: M) -> Self {
        Self {
            center,
            center_vec: DVec3::new(0.0, 0.0, 0.0),
            radius: radius.max(0.0),
            mat,
        }
    }

    /// Creates a new moving sphere.
    pub fn new_moving(center1: DVec3, center2: DVec3, radius: f64, mat: M) -> Self {
        Self {
            center: center1,
            center_vec: center2 - center1,
            radius: radius.max(0.0),
            mat,
        }
    }

    /// Calculates the position of the sphere at a specific time.
    fn current_center(&self, time: f64) -> DVec3 {
        self.center + time * self.center_vec
    }
}

/// Implementation of the `Hittable` trait for the `Sphere`.
/// This allows the sphere to be part of the `HittableList`.
impl<M: Material + Send + Sync> Hittable for Sphere<M> {
    fn hit<'a>(&'a self, r: &Ray, ray_tmin: f64, ray_tmax: f64) -> Option<HitRecord<'a>> {
        let current_center = self.current_center(r.time);

        let oc = current_center - r.origin;
        let a = r.direction.length_squared();
        let h = r.direction.dot(oc);
        let c = oc.length_squared() - self.radius * self.radius;

        let discriminant = h * h - a * c;
        if discriminant < 0.0 {
            return None;
        }

        let sqrtd = discriminant.sqrt();

        // Find the nearest root that lies in the acceptable range.
        let mut root = (h - sqrtd) / a;
        if root <= ray_tmin || root >= ray_tmax {
            root = (h + sqrtd) / a;
            if root <= ray_tmin || root >= ray_tmax {
                return None;
            }
        }

        let t = root;
        let p = r.at(t);
        let outward_normal = (p - current_center) / self.radius;
        let front_face = r.direction.dot(outward_normal) < 0.0;
        let normal = if front_face {
            outward_normal
        } else {
            -outward_normal
        };

        Some(HitRecord {
            p,
            normal,
            t,
            front_face,
            mat: &self.mat, // Pass a reference to the sphere's material.
        })
    }
}
