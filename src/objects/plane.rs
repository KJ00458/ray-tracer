use crate::vec3::Vec3;
use crate::ray::Ray;
use super::{Hittable, HitRecord};

pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
    pub color: [u8; 3],
    pub reflective: bool,
}

impl Plane {
    /// - `point`: any point on the plane, e.g. Vec3::new(0.0, -1.0, 0.0) for a floor
    /// - `normal`: surface normal, e.g. Vec3::new(0.0, 1.0, 0.0) faces upward
    pub fn new(point: Vec3, normal: Vec3, color: [u8; 3], reflective: bool) -> Self {
        Plane { point, normal: normal.normalize(), color, reflective }
    }
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let denom = self.normal.dot(&ray.direction);
        if denom.abs() < 1e-6 { return None; }
        let t = self.point.sub(&ray.origin).dot(&self.normal) / denom;
        if t < t_min || t > t_max { return None; }
        Some(HitRecord { t, point: ray.at(t), normal: self.normal, color: self.color, reflective: self.reflective })
    }
}
