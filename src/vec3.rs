#[derive(Debug, Clone, Copy)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self { Vec3 { x, y, z } }
    pub fn zero() -> Self { Vec3::new(0.0, 0.0, 0.0) }
    pub fn length(&self) -> f64 { (self.x*self.x + self.y*self.y + self.z*self.z).sqrt() }
    pub fn normalize(&self) -> Self { let l = self.length(); Vec3::new(self.x/l, self.y/l, self.z/l) }
    pub fn dot(&self, o: &Vec3) -> f64 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(&self, o: &Vec3) -> Vec3 { Vec3::new(self.y*o.z - self.z*o.y, self.z*o.x - self.x*o.z, self.x*o.y - self.y*o.x) }
    pub fn add(&self, o: &Vec3) -> Vec3 { Vec3::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(&self, o: &Vec3) -> Vec3 { Vec3::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(&self, t: f64) -> Vec3 { Vec3::new(self.x*t, self.y*t, self.z*t) }
    pub fn reflect(&self, n: &Vec3) -> Vec3 { self.sub(&n.scale(2.0 * self.dot(n))) }
}
