use crate::vec3::Vec3;
use crate::ray::Ray;
use super::{Hittable, HitRecord};

pub struct Cylinder {
    pub center: Vec3,
    pub radius: f64,
    pub height: f64,
    pub color: [u8; 3],
    pub reflective: bool,
}

impl Cylinder {
    /// Y-axis aligned cylinder.
    /// - `center`: center point
    /// - `radius`: cylinder radius
    /// - `height`: total height
    pub fn new(center: Vec3, radius: f64, height: f64, color: [u8; 3], reflective: bool) -> Self {
        Cylinder { center, radius, height, color, reflective }
    }
}

impl Hittable for Cylinder {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let oc = Vec3::new(ray.origin.x - self.center.x, 0.0, ray.origin.z - self.center.z);
        let d  = Vec3::new(ray.direction.x, 0.0, ray.direction.z);
        let a = d.dot(&d);
        let b = 2.0 * oc.dot(&d);
        let c = oc.dot(&oc) - self.radius * self.radius;
        let disc = b*b - 4.0*a*c;
        if disc < 0.0 { return None; }
        let half_h = self.height / 2.0;
        for &t in &[(-b - disc.sqrt())/(2.0*a), (-b + disc.sqrt())/(2.0*a)] {
            if t < t_min || t > t_max { continue; }
            let point = ray.at(t);
            if point.y >= self.center.y - half_h && point.y <= self.center.y + half_h {
                let normal = Vec3::new((point.x - self.center.x)/self.radius, 0.0, (point.z - self.center.z)/self.radius);
                return Some(HitRecord { t, point, normal, color: self.color, reflective: self.reflective });
            }
        }
        None
    }
}
