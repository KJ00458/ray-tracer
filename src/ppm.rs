use crate::scene::Scene;

/// Renders the scene and outputs PPM to stdout.
/// Usage: cargo run --release -- --scene=1 > output.ppm
pub fn render(scene: &mut Scene, width: u32, height: u32, _textures: bool) {
    println!("P3");
    println!("{} {}", width, height);
    println!("255");
    let aspect = width as f64 / height as f64;
    for j in 0..height {
        for i in 0..width {
            let u = i as f64 / (width - 1) as f64;
            let v = j as f64 / (height - 1) as f64;
            let ray = scene.camera.get_ray(u, v, aspect);
            let color = scene.cast_ray(&ray, 5);
            println!("{} {} {}", color[0], color[1], color[2]);
        }
    }
}
