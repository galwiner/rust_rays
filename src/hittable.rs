use crate::ray::Ray;
use glam::DVec3;

pub struct HitRecord {
    pub p: DVec3,
    pub normal: DVec3,
    pub t: f64,
    pub front_face: bool,
}

pub trait Hittable {
    fn hit(&self, r: &Ray, ray_tmin: f64, ray_tmax: f64) -> Option<HitRecord>;
}
