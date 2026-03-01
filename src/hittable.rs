use crate::aabb::Aabb;
use crate::material::Material;
use crate::ray::Ray;
use glam::DVec3;

pub struct HitRecord<'mat> {
    pub p: DVec3,
    pub normal: DVec3,
    pub t: f64,
    pub u: f64,
    pub v: f64,
    pub front_face: bool,
    pub mat: &'mat dyn Material,
}

pub trait Hittable: Send + Sync {
    fn hit<'a>(&'a self, r: &Ray, ray_tmin: f64, ray_tmax: f64) -> Option<HitRecord<'a>>;
    fn bounding_box(&self, time0: f64, time1: f64) -> Option<Aabb>;
}
