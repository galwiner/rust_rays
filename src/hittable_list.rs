use crate::hittable::{HitRecord, Hittable};
use crate::ray::Ray;

/// A list of hittable objects that can be placed in the scene.
/// This structure holds a vector of boxed trait objects that implement `Hittable`.
pub struct HittableList {
    objects: Vec<Box<dyn Hittable>>,
}

impl HittableList {
    /// Creates a new, empty list of hittable objects.
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
        }
    }

    /// Adds a new hittable object to the list.
    pub fn add(&mut self, object: Box<dyn Hittable>) {
        self.objects.push(object);
    }
}

/// Implementation of the `Hittable` trait for the `HittableList`.
/// This allows a list of objects to be treated as a single hittable entity.
impl Hittable for HittableList {
    fn hit<'a>(&'a self, r: &Ray, ray_tmin: f64, ray_tmax: f64) -> Option<HitRecord<'a>> {
        let mut temp_rec = None;
        let mut closest_so_far = ray_tmax;

        // Iterate over all objects in the list to find the closest hit.
        for object in &self.objects {
            if let Some(rec) = object.hit(r, ray_tmin, closest_so_far) {
                closest_so_far = rec.t;
                temp_rec = Some(rec);
            }
        }

        temp_rec
    }
}
