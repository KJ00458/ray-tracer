use crate::camera::Camera;
use crate::light::Light;
use crate::objects::{Hittable, HitRecord};
use crate::objects::sphere::Sphere;
use crate::objects::plane::Plane;
use crate::objects::cube::Cube;
use crate::objects::cylinder::Cylinder;
use crate::ray::Ray;
use crate::vec3::Vec3;

pub struct Scene {
    pub camera: Camera,
    pub light: Light,
    spheres: Vec<Sphere>,
    planes: Vec<Plane>,
    cubes: Vec<Cube>,
    cylinders: Vec<Cylinder>,
}

impl Scene {
    pub fn new(camera: Camera, light: Light) -> Self {
        Scene { camera, light, spheres: vec![], planes: vec![], cubes: vec![], cylinders: vec![] }
    }
    pub fn add_sphere(&mut self, s: Sphere) { self.spheres.push(s); }
    pub fn add_plane(&mut self, p: Plane) { self.planes.push(p); }
    pub fn add_cube(&mut self, c: Cube) { self.cubes.push(c); }
    pub fn add_cylinder(&mut self, c: Cylinder) { self.cylinders.push(c); }

    pub fn cast_ray(&self, ray: &Ray, depth: u32) -> [u8; 3] {
        if depth == 0 { return [0, 0, 0]; }
        let mut closest: Option<HitRecord> = None;
        macro_rules! check_hits {
            ($list:expr) => {
                for obj in &$list {
                    if let Some(h) = obj.hit(ray, 0.001, f64::INFINITY) {
                        closest = match closest {
                            None => Some(h),
                            Some(ref c) if h.t < c.t => Some(h),
                            _ => closest,
                        };
                    }
                }
            };
        }
        check_hits!(self.spheres);
        check_hits!(self.planes);
        check_hits!(self.cubes);
        check_hits!(self.cylinders);

        match closest {
            None => sky_color(ray),
            Some(hit) => {
                let shadow = self.in_shadow(&hit.point);
                let diffuse = self.diffuse_light(&hit.point, &hit.normal);
                let intensity = if shadow { 0.1 } else { diffuse * self.light.intensity };
                if hit.reflective {
                    let refl_ray = Ray::new(
                        hit.point.add(&hit.normal.scale(0.001)),
                        ray.direction.reflect(&hit.normal),
                    );
                    let rc = self.cast_ray(&refl_ray, depth - 1);
                    let b = 0.4;
                    return [
                        ((hit.color[0] as f64 * intensity * (1.0-b) + rc[0] as f64 * b).min(255.0)) as u8,
                        ((hit.color[1] as f64 * intensity * (1.0-b) + rc[1] as f64 * b).min(255.0)) as u8,
                        ((hit.color[2] as f64 * intensity * (1.0-b) + rc[2] as f64 * b).min(255.0)) as u8,
                    ];
                }
                [
                    (hit.color[0] as f64 * intensity).min(255.0) as u8,
                    (hit.color[1] as f64 * intensity).min(255.0) as u8,
                    (hit.color[2] as f64 * intensity).min(255.0) as u8,
                ]
            }
        }
    }

    fn in_shadow(&self, point: &Vec3) -> bool {
        let to_light = self.light.position.sub(point);
        let dist = to_light.length();
        let shadow_ray = Ray::new(point.add(&to_light.normalize().scale(0.001)), to_light.normalize());
        macro_rules! shadow_check {
            ($list:expr) => {
                for obj in &$list {
                    if obj.hit(&shadow_ray, 0.001, dist).is_some() { return true; }
                }
            };
        }
        shadow_check!(self.spheres);
        shadow_check!(self.planes);
        shadow_check!(self.cubes);
        shadow_check!(self.cylinders);
        false
    }

    fn diffuse_light(&self, point: &Vec3, normal: &Vec3) -> f64 {
        self.light.position.sub(point).normalize().dot(normal).max(0.0)
    }
}

fn sky_color(ray: &Ray) -> [u8; 3] {
    let t = 0.5 * (ray.direction.y + 1.0);
    [(( 1.0-t)*255.0 + t*135.0) as u8, ((1.0-t)*255.0 + t*206.0) as u8, ((1.0-t)*255.0 + t*235.0) as u8]
}
