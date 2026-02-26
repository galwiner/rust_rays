use crate::material::Material;
use crate::ray::Ray;
use glam::DVec3;

pub struct HitRecord<'mat> {
    pub p: DVec3,
    pub normal: DVec3,
    pub t: f64,
    pub front_face: bool,
    pub mat: &'mat dyn Material,
}

pub trait Hittable: Send + Sync {
    /// Determines if a ray hits the object within a given time interval.
    ///
    /// # Arguments
    /// * `r` - The ray to check for intersection.
    /// * `ray_tmin` - The minimum time of intersection.
    /// * `ray_tmax` - The maximum time of intersection.
    ///
    /// # Returns
    /// An `Option<HitRecord>` containing intersection data if a hit occurs.
    /// The lifetime of the returned `HitRecord` is tied to the lifetime of `&self`,
    /// ensuring the material reference within is always valid.
    fn hit<'a>(&'a self, r: &Ray, ray_tmin: f64, ray_tmax: f64) -> Option<HitRecord<'a>>;
}
