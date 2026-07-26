use crate::vec3::Vec3;
use crate::ray::Ray;

pub struct Camera {
    pub position: Vec3,
    pub target: Vec3,
    pub fov: f64,
}

impl Camera {
    /// - `position`: camera location in 3D space
    /// - `target`: point the camera looks at
    /// - `fov`: field of view in degrees
    pub fn new(position: Vec3, target: Vec3, fov: f64) -> Self {
        Camera { position, target, fov }
    }

    pub fn get_ray(&self, u: f64, v: f64, aspect: f64) -> Ray {
        let forward = self.target.sub(&self.position).normalize();
        let right = forward.cross(&Vec3::new(0.0, 1.0, 0.0)).normalize();
        let up = right.cross(&forward).normalize();
        let half_fov = (self.fov.to_radians() / 2.0).tan();
        let dir = forward
            .add(&right.scale((u * 2.0 - 1.0) * half_fov * aspect))
            .add(&up.scale((1.0 - v * 2.0) * half_fov))
            .normalize();
        Ray::new(self.position, dir)
    }
}
