use crate::camera::Camera;
use crate::hittable_list::HittableList;
use crate::material::{Dielectric, DiffuseLight, EmissiveDielectric, Lambertian, Metal};
use crate::quad::Quad;
use crate::sphere::Sphere;
use crate::texture::{CheckerTexture, ImageTexture, NoiseTexture};
use glam::DVec3;
use rand::Rng;

pub fn random_scene(
    aspect_ratio: f64,
    image_width: u32,
    image_height: u32,
    samples_per_pixel: u32,
    max_depth: u32,
) -> (HittableList, Camera) {
    let mut world = HittableList::new();
    let mut rng = rand::thread_rng();

    let checker =
        CheckerTexture::from_colors(0.32, DVec3::new(0.2, 0.3, 0.1), DVec3::new(0.9, 0.9, 0.9));
    let ground_material = Lambertian::new(Box::new(checker));
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));

    for a in -11..11 {
        for b in -11..11 {
            let choose_mat: f64 = rng.gen();
            let center = DVec3::new(
                a as f64 + 0.9 * rng.gen::<f64>(),
                0.2,
                b as f64 + 0.9 * rng.gen::<f64>(),
            );

            if (center - DVec3::new(4.0, 0.2, 0.0)).length() > 0.9 {
                if choose_mat < 0.8 {
                    // Diffuse
                    let albedo = DVec3::new(rng.gen(), rng.gen(), rng.gen())
                        * DVec3::new(rng.gen(), rng.gen(), rng.gen());
                    let center2 = center + DVec3::new(0.0, rng.gen_range(0.0..0.5), 0.0);
                    world.add(Box::new(Sphere::new_moving(
                        center,
                        center2,
                        0.2,
                        Lambertian::from_color(albedo),
                    )));
                } else if choose_mat < 0.95 {
                    // Metal
                    let albedo = DVec3::new(
                        rng.gen_range(0.5..1.0),
                        rng.gen_range(0.5..1.0),
                        rng.gen_range(0.5..1.0),
                    );
                    let fuzz = rng.gen_range(0.0..0.5);
                    world.add(Box::new(Sphere::new(center, 0.2, Metal::new(albedo, fuzz))));
                } else {
                    // Glass
                    world.add(Box::new(Sphere::new(center, 0.2, Dielectric::new(1.5))));
                }
            }
        }
    }

    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, 1.0, 0.0),
        1.0,
        Dielectric::new(1.5),
    )));
    world.add(Box::new(Sphere::new(
        DVec3::new(-4.0, 1.0, 0.0),
        1.0,
        Lambertian::from_color(DVec3::new(0.4, 0.2, 0.1)),
    )));
    world.add(Box::new(Sphere::new(
        DVec3::new(4.0, 1.0, 0.0),
        1.0,
        Metal::new(DVec3::new(0.7, 0.6, 0.5), 0.0),
    )));

    let cam = Camera::new(
        DVec3::new(13.0, 2.0, 3.0),
        DVec3::new(0.0, 0.0, 0.0),
        DVec3::new(0.0, 1.0, 0.0),
        20.0,
        aspect_ratio,
        0.1,
        10.0,
        image_width,
        image_height,
        samples_per_pixel,
        max_depth,
    );

    (world, cam)
}

pub fn two_spheres(
    aspect_ratio: f64,
    image_width: u32,
    image_height: u32,
    samples_per_pixel: u32,
    max_depth: u32,
) -> (HittableList, Camera) {
    let mut world = HittableList::new();

    let checker1 =
        CheckerTexture::from_colors(0.32, DVec3::new(0.2, 0.3, 0.1), DVec3::new(0.9, 0.9, 0.9));
    let checker2 =
        CheckerTexture::from_colors(0.32, DVec3::new(0.2, 0.3, 0.1), DVec3::new(0.9, 0.9, 0.9));

    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, -10.0, 0.0),
        10.0,
        Lambertian::new(Box::new(checker1)),
    )));
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, 10.0, 0.0),
        10.0,
        Lambertian::new(Box::new(checker2)),
    )));

    let cam = Camera::new(
        DVec3::new(13.0, 2.0, 3.0),
        DVec3::new(0.0, 0.0, 0.0),
        DVec3::new(0.0, 1.0, 0.0),
        20.0,
        aspect_ratio,
        0.0,
        10.0,
        image_width,
        image_height,
        samples_per_pixel,
        max_depth,
    );

    (world, cam)
}

pub fn earth(
    aspect_ratio: f64,
    image_width: u32,
    image_height: u32,
    samples_per_pixel: u32,
    max_depth: u32,
) -> (HittableList, Camera) {
    let mut world = HittableList::new();

    let checker =
        CheckerTexture::from_colors(0.32, DVec3::new(0.2, 0.3, 0.1), DVec3::new(0.9, 0.9, 0.9));
    let ground_material = Lambertian::new(Box::new(checker));
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));

    let earth_mat1 = Lambertian::new(Box::new(ImageTexture::new("earthmap.jpg")));
    let earth_mat2 = Lambertian::new(Box::new(ImageTexture::new("earthmap.jpg")));
    let earth_mat3 = Lambertian::new(Box::new(ImageTexture::new("earthmap.jpg")));

    world.add(Box::new(Sphere::new(
        DVec3::new(-4.0, 2.0, 0.0),
        2.0,
        earth_mat1,
    )));
    world.add(Box::new(Sphere::new(
        DVec3::new(4.0, 2.0, 0.0),
        2.0,
        earth_mat2,
    )));
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, 2.0, -4.0),
        2.0,
        earth_mat3,
    )));

    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, 2.0, 0.0),
        2.0,
        Dielectric::new(1.5),
    )));

    let cam = Camera::new(
        DVec3::new(26.0, 6.0, 12.0),
        DVec3::new(0.0, 1.0, 0.0),
        DVec3::new(0.0, 1.0, 0.0),
        20.0,
        aspect_ratio,
        0.0,
        10.0,
        image_width,
        image_height,
        samples_per_pixel,
        max_depth,
    );

    (world, cam)
}

pub fn two_perlin_spheres(
    aspect_ratio: f64,
    image_width: u32,
    image_height: u32,
    samples_per_pixel: u32,
    max_depth: u32,
) -> (HittableList, Camera) {
    let mut world = HittableList::new();

    let pertext1 = NoiseTexture::new(4.0);
    let pertext2 = NoiseTexture::new(4.0);

    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, -1000.0, 0.0),
        1000.0,
        Lambertian::new(Box::new(pertext1)),
    )));
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, 2.0, 0.0),
        2.0,
        Lambertian::new(Box::new(pertext2)),
    )));

    let cam = Camera::new(
        DVec3::new(13.0, 2.0, 3.0),
        DVec3::new(0.0, 0.0, 0.0),
        DVec3::new(0.0, 1.0, 0.0),
        20.0,
        aspect_ratio,
        0.0,
        10.0,
        image_width,
        image_height,
        samples_per_pixel,
        max_depth,
    );

    (world, cam)
}

pub fn quads(
    aspect_ratio: f64,
    image_width: u32,
    image_height: u32,
    samples_per_pixel: u32,
    max_depth: u32,
) -> (HittableList, Camera) {
    let mut world = HittableList::new();

    let left_red = Lambertian::from_color(DVec3::new(1.0, 0.2, 0.2));
    let back_green = Lambertian::from_color(DVec3::new(0.2, 1.0, 0.2));
    let right_blue = Lambertian::from_color(DVec3::new(0.2, 0.2, 1.0));
    let upper_orange = Lambertian::from_color(DVec3::new(1.0, 0.5, 0.0));
    let lower_teal = Lambertian::from_color(DVec3::new(0.2, 0.8, 0.8));

    world.add(Box::new(Quad::new(
        DVec3::new(-3.0, -2.0, 5.0),
        DVec3::new(0.0, 0.0, -4.0),
        DVec3::new(0.0, 4.0, 0.0),
        left_red,
    )));
    world.add(Box::new(Quad::new(
        DVec3::new(-2.0, -2.0, 0.0),
        DVec3::new(4.0, 0.0, 0.0),
        DVec3::new(0.0, 4.0, 0.0),
        back_green,
    )));
    world.add(Box::new(Quad::new(
        DVec3::new(3.0, -2.0, 1.0),
        DVec3::new(0.0, 0.0, 4.0),
        DVec3::new(0.0, 4.0, 0.0),
        right_blue,
    )));
    world.add(Box::new(Quad::new(
        DVec3::new(-2.0, 3.0, 1.0),
        DVec3::new(4.0, 0.0, 0.0),
        DVec3::new(0.0, 0.0, 4.0),
        upper_orange,
    )));
    world.add(Box::new(Quad::new(
        DVec3::new(-2.0, -3.0, 5.0),
        DVec3::new(4.0, 0.0, 0.0),
        DVec3::new(0.0, 0.0, -4.0),
        lower_teal,
    )));

    let cam = Camera::new(
        DVec3::new(0.0, 0.0, 9.0),
        DVec3::new(0.0, 0.0, 0.0),
        DVec3::new(0.0, 1.0, 0.0),
        80.0,
        aspect_ratio,
        0.0,
        10.0,
        image_width,
        image_height,
        samples_per_pixel,
        max_depth,
    );

    (world, cam)
}

pub fn simple_light(
    aspect_ratio: f64,
    image_width: u32,
    image_height: u32,
    samples_per_pixel: u32,
    max_depth: u32,
) -> (HittableList, Camera) {
    let mut world = HittableList::new();

    let pertext = NoiseTexture::new(4.0);
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, -1000.0, 0.0),
        1000.0,
        Lambertian::new(Box::new(pertext)),
    )));
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, 2.0, 0.0),
        2.0,
        Lambertian::new(Box::new(NoiseTexture::new(4.0))),
    )));

    let difflight = DiffuseLight::from_color(DVec3::new(4.0, 4.0, 4.0));
    world.add(Box::new(Quad::new(
        DVec3::new(3.0, 1.0, -2.0),
        DVec3::new(2.0, 0.0, 0.0),
        DVec3::new(0.0, 2.0, 0.0),
        difflight,
    )));

    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, 7.0, 0.0),
        2.0,
        DiffuseLight::from_color(DVec3::new(4.0, 4.0, 4.0)),
    )));

    let cam = Camera::new(
        DVec3::new(26.0, 3.0, 6.0),
        DVec3::new(0.0, 2.0, 0.0),
        DVec3::new(0.0, 1.0, 0.0),
        20.0,
        aspect_ratio,
        0.0,
        10.0,
        image_width,
        image_height,
        samples_per_pixel,
        max_depth,
    );

    (world, cam)
}

pub fn emissive_glass(
    aspect_ratio: f64,
    image_width: u32,
    image_height: u32,
    samples_per_pixel: u32,
    max_depth: u32,
) -> (HittableList, Camera) {
    let mut world = HittableList::new();

    // Checker ground — the distorted checker pattern shows refraction clearly
    let checker = CheckerTexture::from_colors(
        0.5,
        DVec3::new(0.1, 0.1, 0.1),
        DVec3::new(0.9, 0.9, 0.9),
    );
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, -1000.0, 0.0),
        1000.0,
        Lambertian::new(Box::new(checker)),
    )));

    // Colored spheres behind the glass — their refracted images appear inside
    world.add(Box::new(Sphere::new(
        DVec3::new(-2.0, 1.0, -1.5),
        0.7,
        Lambertian::from_color(DVec3::new(0.8, 0.1, 0.1)),
    )));
    world.add(Box::new(Sphere::new(
        DVec3::new(2.0, 1.0, -1.5),
        0.7,
        Lambertian::from_color(DVec3::new(0.1, 0.1, 0.8)),
    )));

    // The emissive glass sphere — emission lowered so refraction isn't washed out
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, 1.0, 0.0),
        1.0,
        EmissiveDielectric::from_color(1.5, DVec3::new(0.0, 0.05, 0.0)),
    )));

    // Metal sphere to catch reflected green light
    world.add(Box::new(Sphere::new(
        DVec3::new(3.0, 0.5, 1.0),
        0.5,
        Metal::new(DVec3::new(0.8, 0.8, 0.8), 0.0),
    )));

    let cam = Camera::new(
        DVec3::new(0.0, 2.0, 6.0),
        DVec3::new(0.0, 1.0, 0.0),
        DVec3::new(0.0, 1.0, 0.0),
        30.0,
        aspect_ratio,
        0.0,
        10.0,
        image_width,
        image_height,
        samples_per_pixel,
        max_depth,
    );

    (world, cam)
}

pub fn cornell_box(
    _aspect_ratio: f64,
    image_width: u32,
    image_height: u32,
    samples_per_pixel: u32,
    max_depth: u32,
) -> (HittableList, Camera) {
    let mut world = HittableList::new();

    let red   = Lambertian::from_color(DVec3::new(0.65, 0.05, 0.05));
    let green = Lambertian::from_color(DVec3::new(0.12, 0.45, 0.15));
    let light = DiffuseLight::from_color(DVec3::new(15.0, 15.0, 15.0));
    let white = DVec3::new(0.73, 0.73, 0.73);

    // Cornell box walls (555 × 555 × 555)
    world.add(Box::new(Quad::new(  // right wall (x=555) — green
        DVec3::new(555.0, 0.0, 0.0),
        DVec3::new(0.0, 555.0, 0.0),
        DVec3::new(0.0, 0.0, 555.0),
        green,
    )));
    world.add(Box::new(Quad::new(  // left wall (x=0) — red
        DVec3::new(0.0, 0.0, 0.0),
        DVec3::new(0.0, 555.0, 0.0),
        DVec3::new(0.0, 0.0, 555.0),
        red,
    )));
    world.add(Box::new(Quad::new(  // area light (y=554)
        DVec3::new(343.0, 554.0, 332.0),
        DVec3::new(-130.0, 0.0, 0.0),
        DVec3::new(0.0, 0.0, -105.0),
        light,
    )));
    world.add(Box::new(Quad::new(  // floor (y=0)
        DVec3::new(0.0, 0.0, 0.0),
        DVec3::new(555.0, 0.0, 0.0),
        DVec3::new(0.0, 0.0, 555.0),
        Lambertian::from_color(white),
    )));
    world.add(Box::new(Quad::new(  // ceiling (y=555)
        DVec3::new(555.0, 555.0, 555.0),
        DVec3::new(-555.0, 0.0, 0.0),
        DVec3::new(0.0, 0.0, -555.0),
        Lambertian::from_color(white),
    )));
    world.add(Box::new(Quad::new(  // back wall (z=555)
        DVec3::new(0.0, 0.0, 555.0),
        DVec3::new(555.0, 0.0, 0.0),
        DVec3::new(0.0, 555.0, 0.0),
        Lambertian::from_color(white),
    )));

    // Short box (roughly 165 × 165 × 165)
    add_box(&mut world, DVec3::new(130.0, 0.0, 65.0), DVec3::new(295.0, 165.0, 230.0), white);
    // Tall box (roughly 165 × 330 × 165)
    add_box(&mut world, DVec3::new(265.0, 0.0, 295.0), DVec3::new(430.0, 330.0, 460.0), white);

    let cam = Camera::new(
        DVec3::new(278.0, 278.0, -800.0),
        DVec3::new(278.0, 278.0, 0.0),
        DVec3::new(0.0, 1.0, 0.0),
        40.0,
        1.0, // square image
        0.0,
        1.0,
        image_width,
        image_height,
        samples_per_pixel,
        max_depth,
    );

    (world, cam)
}

/// Adds an axis-aligned box (6 quads) to the world, with outward-facing normals.
fn add_box(world: &mut HittableList, a: DVec3, b: DVec3, color: DVec3) {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let dz = b.z - a.z;
    let m = || Lambertian::from_color(color);

    // front  (z=a.z, normal -z): u×v = (0,dy,0)×(dx,0,0) = (0,0,-dy·dx)
    world.add(Box::new(Quad::new(a,                          DVec3::new(0.0, dy, 0.0), DVec3::new(dx, 0.0, 0.0),  m())));
    // back   (z=b.z, normal +z): u×v = (dx,0,0)×(0,dy,0) = (0,0,dx·dy)
    world.add(Box::new(Quad::new(DVec3::new(a.x, a.y, b.z), DVec3::new(dx, 0.0, 0.0), DVec3::new(0.0, dy, 0.0),  m())));
    // left   (x=a.x, normal -x): u×v = (0,0,dz)×(0,dy,0) = (-dz·dy,0,0)
    world.add(Box::new(Quad::new(a,                          DVec3::new(0.0, 0.0, dz), DVec3::new(0.0, dy, 0.0),  m())));
    // right  (x=b.x, normal +x): u×v = (0,dy,0)×(0,0,dz) = (dy·dz,0,0)
    world.add(Box::new(Quad::new(DVec3::new(b.x, a.y, a.z), DVec3::new(0.0, dy, 0.0), DVec3::new(0.0, 0.0, dz),  m())));
    // bottom (y=a.y, normal -y): u×v = (dx,0,0)×(0,0,dz) = (0,-dx·dz,0)
    world.add(Box::new(Quad::new(a,                          DVec3::new(dx, 0.0, 0.0), DVec3::new(0.0, 0.0, dz),  m())));
    // top    (y=b.y, normal +y): u×v = (0,0,dz)×(dx,0,0) = (0,dz·dx,0)
    world.add(Box::new(Quad::new(DVec3::new(a.x, b.y, a.z), DVec3::new(0.0, 0.0, dz), DVec3::new(dx, 0.0, 0.0),  m())));
}
