mod vec3;
mod ray;
mod camera;
mod light;
mod objects;
mod scene;
mod ppm;

use std::env;
use camera::Camera;
use light::Light;
use objects::{sphere::Sphere, plane::Plane, cube::Cube, cylinder::Cylinder};
use scene::Scene;
use vec3::Vec3;

fn main() {
    let args: Vec<String> = env::args().collect();
    let width: u32 = 200;
    let height: u32 = 150;

    let reflections = args.contains(&"-r".to_string());
    let textures = args.contains(&"-t".to_string());

    let scene_num: u32 = args.iter()
        .find(|a| a.starts_with("--scene="))
        .and_then(|a| a.split('=').nth(1))
        .and_then(|n| n.parse().ok())
        .unwrap_or(1);

    let mut scene = build_scene(scene_num, reflections);
    ppm::render(&mut scene, width, height, textures);
}

fn build_scene(scene_num: u32, reflections: bool) -> Scene {
    match scene_num {
        1 => {
            let camera = Camera::new(Vec3::new(0.0, 0.0, -5.0), Vec3::new(0.0, 0.0, 0.0), 60.0);
            let light = Light::new(Vec3::new(5.0, 10.0, -5.0), 1.0);
            let mut scene = Scene::new(camera, light);
            scene.add_sphere(Sphere::new(Vec3::new(0.0, 0.0, 0.0), 1.0, [255, 50, 50], reflections));
            scene
        }
        2 => {
            let camera = Camera::new(Vec3::new(0.0, 3.0, -6.0), Vec3::new(0.0, 0.0, 0.0), 60.0);
            let light = Light::new(Vec3::new(5.0, 10.0, -5.0), 0.5);
            let mut scene = Scene::new(camera, light);
            scene.add_plane(Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0), [180, 180, 180], reflections));
            scene.add_cube(Cube::new(Vec3::new(0.0, 0.0, 0.0), 1.0, [50, 100, 255], reflections));
            scene
        }
        3 => {
            let camera = Camera::new(Vec3::new(0.0, 3.0, -7.0), Vec3::new(0.0, 0.0, 0.0), 60.0);
            let light = Light::new(Vec3::new(5.0, 10.0, -5.0), 1.0);
            let mut scene = Scene::new(camera, light);
            scene.add_sphere(Sphere::new(Vec3::new(-2.0, 0.5, 0.0), 0.8, [255, 80, 80], reflections));
            scene.add_cube(Cube::new(Vec3::new(0.5, 0.0, 0.0), 0.9, [80, 80, 255], reflections));
            scene.add_cylinder(Cylinder::new(Vec3::new(2.5, 0.0, 0.0), 0.5, 1.5, [80, 200, 80], reflections));
            scene.add_plane(Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0), [200, 200, 200], reflections));
            scene
        }
        4 => {
            let camera = Camera::new(Vec3::new(5.0, 5.0, -5.0), Vec3::new(0.0, 0.0, 0.0), 60.0);
            let light = Light::new(Vec3::new(5.0, 10.0, -5.0), 1.0);
            let mut scene = Scene::new(camera, light);
            scene.add_sphere(Sphere::new(Vec3::new(-2.0, 0.5, 0.0), 0.8, [255, 80, 80], reflections));
            scene.add_cube(Cube::new(Vec3::new(0.5, 0.0, 0.0), 0.9, [80, 80, 255], reflections));
            scene.add_cylinder(Cylinder::new(Vec3::new(2.5, 0.0, 0.0), 0.5, 1.5, [80, 200, 80], reflections));
            scene.add_plane(Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0), [200, 200, 200], reflections));
            scene
        }
        _ => panic!("Unknown scene number. Use --scene=1 through --scene=4"),
    }
}
