use crate::vec3::Vec3;

pub struct Light {
    pub position: Vec3,
    /// Brightness: 0.0 (dark) to 1.0 (full)
    pub intensity: f64,
}

impl Light {
    pub fn new(position: Vec3, intensity: f64) -> Self { Light { position, intensity } }
}
