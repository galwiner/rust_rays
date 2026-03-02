use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::ray::Ray;
use rand::Rng;

pub struct BvhNode {
    left: Box<dyn Hittable>,
    right: Option<Box<dyn Hittable>>,
    box_: Aabb,
}

impl BvhNode {
    pub fn build(mut objects: Vec<Box<dyn Hittable>>, time0: f64, time1: f64) -> Box<dyn Hittable> {
        let axis = rand::thread_rng().gen_range(0..3);

        objects.sort_by(|a, b| {
            let box_a = a
                .bounding_box(time0, time1)
                .expect("No bounding box in BvhNode");
            let box_b = b
                .bounding_box(time0, time1)
                .expect("No bounding box in BvhNode");
            box_a.minimum[axis]
                .partial_cmp(&box_b.minimum[axis])
                .unwrap()
        });

        let len = objects.len();
        if len == 1 {
            objects.remove(0)
        } else if len == 2 {
            let right = objects.pop().unwrap();
            let left = objects.pop().unwrap();
            let box_left = left.bounding_box(time0, time1).unwrap();
            let box_right = right.bounding_box(time0, time1).unwrap();
            let box_ = Aabb::surrounding_box(&box_left, &box_right);
            Box::new(BvhNode {
                left,
                right: Some(right),
                box_,
            })
        } else {
            let right_objects = objects.split_off(len / 2);
            let left = BvhNode::build(objects, time0, time1);
            let right = BvhNode::build(right_objects, time0, time1);
            let box_left = left.bounding_box(time0, time1).unwrap();
            let box_right = right.bounding_box(time0, time1).unwrap();
            let box_ = Aabb::surrounding_box(&box_left, &box_right);
            Box::new(BvhNode {
                left,
                right: Some(right),
                box_,
            })
        }
    }
}

impl Hittable for BvhNode {
    fn hit<'a>(&'a self, r: &Ray, ray_tmin: f64, ray_tmax: f64) -> Option<HitRecord<'a>> {
        if !self.box_.hit(r, ray_tmin, ray_tmax) {
            return None;
        }

        let hit_left = self.left.hit(r, ray_tmin, ray_tmax);
        let t_max_for_right = hit_left.as_ref().map_or(ray_tmax, |rec| rec.t);
        let hit_right = self
            .right
            .as_ref()
            .and_then(|right_node| right_node.hit(r, ray_tmin, t_max_for_right));

        if hit_right.is_some() {
            hit_right
        } else {
            hit_left
        }
    }

    fn bounding_box(&self, _time0: f64, _time1: f64) -> Option<Aabb> {
        Some(self.box_)
    }
}
