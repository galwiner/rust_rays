use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use glam::DVec3;

pub struct Quad<M: Material> {
    q: DVec3,
    u: DVec3,
    v: DVec3,
    mat: M,
    bbox: Aabb,
    normal: DVec3,
    d: f64,
    w: DVec3,
}

impl<M: Material> Quad<M> {
    pub fn new(q: DVec3, u: DVec3, v: DVec3, mat: M) -> Self {
        let n = u.cross(v);
        let normal = n.normalize();
        let d = normal.dot(q);
        let w = n / n.length_squared();

        let bbox = Self::set_bounding_box(q, u, v);

        Self {
            q,
            u,
            v,
            mat,
            bbox,
            normal,
            d,
            w,
        }
    }

    fn set_bounding_box(q: DVec3, u: DVec3, v: DVec3) -> Aabb {
        let p0 = q;
        let p1 = q + u;
        let p2 = q + v;
        let p3 = q + u + v;

        let mut min = DVec3::new(
            p0.x.min(p1.x).min(p2.x).min(p3.x),
            p0.y.min(p1.y).min(p2.y).min(p3.y),
            p0.z.min(p1.z).min(p2.z).min(p3.z),
        );
        let mut max = DVec3::new(
            p0.x.max(p1.x).max(p2.x).max(p3.x),
            p0.y.max(p1.y).max(p2.y).max(p3.y),
            p0.z.max(p1.z).max(p2.z).max(p3.z),
        );

        let pad = 0.0001;
        if (max.x - min.x).abs() < pad {
            min.x -= pad;
            max.x += pad;
        }
        if (max.y - min.y).abs() < pad {
            min.y -= pad;
            max.y += pad;
        }
        if (max.z - min.z).abs() < pad {
            min.z -= pad;
            max.z += pad;
        }

        Aabb::new(min, max)
    }
}

impl<M: Material + Send + Sync> Hittable for Quad<M> {
    fn hit<'a>(&'a self, r: &Ray, ray_tmin: f64, ray_tmax: f64) -> Option<HitRecord<'a>> {
        let denom = self.normal.dot(r.direction);

        // No hit if the ray is parallel to the plane.
        if denom.abs() < 1e-8 {
            return None;
        }

        // Return None if the hit point parameter t is outside the ray interval.
        let t = (self.d - self.normal.dot(r.origin)) / denom;
        if t < ray_tmin || t > ray_tmax {
            return None;
        }

        // Determine if the hit point lies within the planar shape using its plane coordinates.
        let intersection = r.at(t);
        let planar_hitpt_vector = intersection - self.q;
        let alpha = self.w.dot(planar_hitpt_vector.cross(self.v));
        let beta = self.w.dot(self.u.cross(planar_hitpt_vector));

        if !(0.0..=1.0).contains(&alpha) || !(0.0..=1.0).contains(&beta) {
            return None;
        }

        let front_face = r.direction.dot(self.normal) < 0.0;
        let normal = if front_face {
            self.normal
        } else {
            -self.normal
        };

        Some(HitRecord {
            p: intersection,
            normal,
            t,
            u: alpha,
            v: beta,
            front_face,
            mat: &self.mat,
        })
    }

    fn bounding_box(&self, _time0: f64, _time1: f64) -> Option<Aabb> {
        Some(self.bbox)
    }
}
