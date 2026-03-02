use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use glam::DVec3;

pub struct Sphere<M: Material> {
    center: DVec3,
    center_vec: DVec3,
    radius: f64,
    mat: M,
}

impl<M: Material> Sphere<M> {
    pub fn new(center: DVec3, radius: f64, mat: M) -> Self {
        Self {
            center,
            center_vec: DVec3::new(0.0, 0.0, 0.0),
            radius: radius.max(0.0),
            mat,
            
            
        }
    }

    pub fn new_moving(center1: DVec3, center2: DVec3, radius: f64, mat: M) -> Self {
        Self {
            center: center1,
            center_vec: center2 - center1,
            radius: radius.max(0.0),
            mat,
            
            
        }
    }

    fn current_center(&self, time: f64) -> DVec3 {
        self.center + time * self.center_vec
    }

    fn get_sphere_uv(p: DVec3) -> (f64, f64) {
        let theta = (-p.y).acos();
        let phi = (-p.z).atan2(p.x) + std::f64::consts::PI;

        let u = phi / (2.0 * std::f64::consts::PI);
        let v = theta / std::f64::consts::PI;
        (u, v)
    }
}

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
        let (u, v) = Self::get_sphere_uv(outward_normal);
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
            
            
            u,
            v,
            front_face,
            mat: &self.mat,
            
            
        })
    }

    fn bounding_box(&self, time0: f64, time1: f64) -> Option<Aabb> {
        let box0 = Aabb::new(
            self.current_center(time0) - DVec3::splat(self.radius),
            self.current_center(time0) + DVec3::splat(self.radius),
        );
        let box1 = Aabb::new(
            self.current_center(time1) - DVec3::splat(self.radius),
            self.current_center(time1) + DVec3::splat(self.radius),
        );
        Some(Aabb::surrounding_box(&box0, &box1))
    }
}
