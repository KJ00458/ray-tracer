use crate::vec3::Vec3;
use crate::ray::Ray;
use super::{Hittable, HitRecord};

pub struct Sphere {
    pub center: Vec3,
    pub radius: f64,
    pub color: [u8; 3],
    pub reflective: bool,
}

impl Sphere {
    /// - `center`: e.g. Vec3::new(1.0, 1.0, 1.0)
    /// - `radius`: sphere radius
    /// - `color`: RGB e.g. [255, 0, 0]
    /// - `reflective`: enable reflection
    pub fn new(center: Vec3, radius: f64, color: [u8; 3], reflective: bool) -> Self {
        Sphere { center, radius, color, reflective }
    }
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let oc = ray.origin.sub(&self.center);
        let a = ray.direction.dot(&ray.direction);
        let b = 2.0 * oc.dot(&ray.direction);
        let c = oc.dot(&oc) - self.radius * self.radius;
        let disc = b*b - 4.0*a*c;
        if disc < 0.0 { return None; }
        let mut t = (-b - disc.sqrt()) / (2.0*a);
        if t < t_min || t > t_max {
            t = (-b + disc.sqrt()) / (2.0*a);
            if t < t_min || t > t_max { return None; }
        }
        let point = ray.at(t);
        let normal = point.sub(&self.center).normalize();
        Some(HitRecord { t, point, normal, color: self.color, reflective: self.reflective })
    }
}
