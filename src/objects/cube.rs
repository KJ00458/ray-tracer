use crate::vec3::Vec3;
use crate::ray::Ray;
use super::{Hittable, HitRecord};

pub struct Cube {
    pub center: Vec3,
    pub half_size: f64,
    pub color: [u8; 3],
    pub reflective: bool,
}

impl Cube {
    /// - `center`: center of the cube
    /// - `half_size`: half the side length (half_size=1.0 → 2×2×2 cube)
    pub fn new(center: Vec3, half_size: f64, color: [u8; 3], reflective: bool) -> Self {
        Cube { center, half_size, color, reflective }
    }
}

impl Hittable for Cube {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let min = self.center.sub(&Vec3::new(self.half_size, self.half_size, self.half_size));
        let max = self.center.add(&Vec3::new(self.half_size, self.half_size, self.half_size));
        let inv = Vec3::new(1.0/ray.direction.x, 1.0/ray.direction.y, 1.0/ray.direction.z);
        let t1 = (min.x - ray.origin.x) * inv.x;
        let t2 = (max.x - ray.origin.x) * inv.x;
        let t3 = (min.y - ray.origin.y) * inv.y;
        let t4 = (max.y - ray.origin.y) * inv.y;
        let t5 = (min.z - ray.origin.z) * inv.z;
        let t6 = (max.z - ray.origin.z) * inv.z;
        let tmin = t1.min(t2).max(t3.min(t4)).max(t5.min(t6));
        let tmax = t1.max(t2).min(t3.max(t4)).min(t5.max(t6));
        if tmax < 0.0 || tmin > tmax { return None; }
        let t = if tmin < t_min { tmax } else { tmin };
        if t < t_min || t > t_max { return None; }
        let point = ray.at(t);
        let local = point.sub(&self.center);
        let abs_l = Vec3::new(local.x.abs(), local.y.abs(), local.z.abs());
        let normal = if abs_l.x >= abs_l.y && abs_l.x >= abs_l.z {
            Vec3::new(local.x.signum(), 0.0, 0.0)
        } else if abs_l.y >= abs_l.x && abs_l.y >= abs_l.z {
            Vec3::new(0.0, local.y.signum(), 0.0)
        } else {
            Vec3::new(0.0, 0.0, local.z.signum())
        };
        Some(HitRecord { t, point, normal, color: self.color, reflective: self.reflective })
    }
}
