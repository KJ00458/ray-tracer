# Ray Tracer

A ray tracer written in Rust that renders 3D scenes into PPM images. Supports spheres, cubes, flat planes, and cylinders with diffuse lighting, shadows, and optional reflection.

## Features

- **Objects:** Sphere, Cube, Flat Plane, Cylinder
- **Lighting:** Diffuse shading, shadows, configurable brightness
- **Camera:** Configurable position, look-at target, and FOV
- **Output:** PPM (P3) format, default 800×600
- **Bonus:** Reflection (`-r` flag), Texture placeholder (`-t` flag)

---

## Usage

### Build

```bash
cargo build --release
```

### Render Scenes

```bash
cargo run --release -- --scene=1 > scene1.ppm   # Sphere
cargo run --release -- --scene=2 > scene2.ppm   # Plane + Cube (dim)
cargo run --release -- --scene=3 > scene3.ppm   # All objects
cargo run --release -- --scene=4 > scene4.ppm   # All objects, new camera angle
```

### Enable Bonus Reflection

```bash
cargo run --release -- --scene=3 -r > scene3_reflect.ppm
```

### Quick Test (small resolution)

Change `width`/`height` in `src/main.rs` to e.g. `200` and `150` for fast iteration.

---

## Scene Descriptions

| Scene | Description |
|-------|-------------|
| 1 | Single red sphere |
| 2 | Flat grey plane + blue cube, brightness 0.5 |
| 3 | Sphere + cube + cylinder + plane, full brightness |
| 4 | Same as Scene 3, different camera angle |

---

## Code Examples

### Create a Sphere

```rust
let sphere = Sphere::new(Vec3::new(1.0, 1.0, 1.0), 0.8, [255, 0, 0], false);
scene.add_sphere(sphere);
```

### Create a Cube

```rust
let cube = Cube::new(Vec3::new(0.0, 0.0, 0.0), 1.0, [0, 0, 255], false);
scene.add_cube(cube);
```

### Create a Flat Plane

```rust
// Floor at y=-1, normal facing up
let plane = Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0), [200, 200, 200], false);
scene.add_plane(plane);
```

### Create a Cylinder

```rust
// At (2,0,0), radius=0.5, height=1.5, green
let cyl = Cylinder::new(Vec3::new(2.0, 0.0, 0.0), 0.5, 1.5, [0, 200, 0], false);
scene.add_cylinder(cyl);
```

### Change Brightness

```rust
// 1.0 = full, 0.5 = half brightness
let light = Light::new(Vec3::new(5.0, 10.0, -5.0), 0.5);
```

### Change Camera Position and Angle

```rust
let camera = Camera::new(
    Vec3::new(5.0, 5.0, -5.0),  // camera position
    Vec3::new(0.0, 0.0, 0.0),   // look-at target
    60.0,                        // field of view in degrees
);
```

---

## PPM Format

The output is plain-text PPM (P3). Open with GIMP, IrfanView, or convert:

```bash
convert output.ppm output.png
```

---

## Project Structure

```
src/
├── main.rs          # Entry point, scene builder, CLI flags
├── vec3.rs          # 3D vector math
├── ray.rs           # Ray struct
├── camera.rs        # Camera (position, target, FOV)
├── light.rs         # Point light with intensity
├── scene.rs         # Ray casting, shading, shadows, reflection
├── ppm.rs           # PPM renderer
└── objects/
    ├── mod.rs       # Hittable trait, HitRecord
    ├── sphere.rs
    ├── plane.rs
    ├── cube.rs
    └── cylinder.rs
```
