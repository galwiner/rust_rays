use clap::{Parser, ValueEnum};
use glam::DVec3;
use rand::Rng;
use rust_rays::{
    camera::Camera,
    hittable_list::HittableList,
    material::{Dielectric, Lambertian, Metal},
    sphere::Sphere,
    texture::CheckerTexture,
};
use std::io::{self, Write};
use std::time::Instant;

// 1. arg_required_else_help = true is the magic flag!
// It forces the program to print the help menu if run with 0 arguments.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None, arg_required_else_help = true)]
struct Args {
    /// List all available scenes and exit
    #[arg(long)]
    list_scenes: bool,

    /// The scene to render
    #[arg(short, long, required_unless_present = "list_scenes")]
    scene: Option<SceneType>,

    /// Output file
    #[arg(short, long, default_value = "image.ppm")]
    out: String,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
enum SceneType {
    Random,
    TwoSpheres,
}

fn main() {
    let args = Args::parse();

    if args.list_scenes {
        println!("Available scenes:");
        for scene in SceneType::value_variants() {
            println!("  - {}", scene.to_possible_value().unwrap().get_name());
        }
        return;
    }

    let selected_scene = args.scene.unwrap();

    let aspect_ratio = 16.0 / 9.0;
    let image_width: u32 = 1200;
    let image_height = ((image_width as f64 / aspect_ratio) as u32).max(1);
    let samples_per_pixel = 500;
    let max_depth = 50;

    eprintln!("Building scene...");

    let (world, cam) = match selected_scene {
        SceneType::Random => random_scene(
            aspect_ratio,
            image_width,
            image_height,
            samples_per_pixel,
            max_depth,
        ),
        SceneType::TwoSpheres => two_spheres(
            aspect_ratio,
            image_width,
            image_height,
            samples_per_pixel,
            max_depth,
        ),
    };

    let bvh = rust_rays::bvh::BvhNode::build(world.into_objects(), 0.0, 1.0);

    eprintln!("Rendering {:?} scene (CLI)...", selected_scene);
    let start = Instant::now();
    let image_bytes = cam.render(&*bvh);
    let duration = start.elapsed();

    if args.out == "-" {
        io::stdout().write_all(&image_bytes).unwrap();
    } else {
        std::fs::write(&args.out, &image_bytes).unwrap();
        eprintln!("Image saved to {}", args.out);
    }

    eprintln!("Render finished in: {:?}", duration);
}

// --- SCENE DEFINITIONS ---

fn random_scene(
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
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, -1000.0, 0.0),
        1000.0,
        Lambertian::new(Box::new(checker)),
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
                    let albedo = DVec3::new(
                        rng.gen_range(0.5..1.0),
                        rng.gen_range(0.5..1.0),
                        rng.gen_range(0.5..1.0),
                    );
                    let fuzz = rng.gen_range(0.0..0.5);
                    world.add(Box::new(Sphere::new(center, 0.2, Metal::new(albedo, fuzz))));
                } else {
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

fn two_spheres(
    aspect_ratio: f64,
    image_width: u32,
    image_height: u32,
    samples_per_pixel: u32,
    max_depth: u32,
) -> (HittableList, Camera) {
    let mut world = HittableList::new();
    let checker =
        CheckerTexture::from_colors(10.0, DVec3::new(0.2, 0.3, 0.1), DVec3::new(0.9, 0.9, 0.9));

    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, -10.0, 0.0),
        10.0,
        Lambertian::new(Box::new(checker)),
    )));
    world.add(Box::new(Sphere::new(
        DVec3::new(0.0, 10.0, 0.0),
        10.0,
        Lambertian::from_color(DVec3::new(0.4, 0.2, 0.1)),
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
