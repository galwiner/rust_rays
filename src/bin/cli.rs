use clap::{Parser, ValueEnum};
use rust_rays::scenes::{
    cornell_box, earth, emissive_glass, quads, random_scene, simple_light, two_perlin_spheres,
    two_spheres,
};
use std::io::{self, Write};
use std::time::Instant;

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

    /// Samples per pixel (overrides per-scene default)
    #[arg(short = 'S', long)]
    samples: Option<u32>,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
enum SceneType {
    Random,
    TwoSpheres,
    Earth,
    TwoPerlinSpheres,
    Quads,
    SimpleLight,
    EmissiveGlass,
    CornellBox,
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
    let samples_per_pixel = args.samples.unwrap_or(1000);
    let max_depth = 50;

    eprintln!("Building scene...");

    let (world, cam) = match selected_scene {
        SceneType::CornellBox => cornell_box(1.0, 600, 600, samples_per_pixel, 50),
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
        SceneType::Earth => earth(
            aspect_ratio,
            image_width,
            image_height,
            samples_per_pixel,
            max_depth,
        ),
        SceneType::TwoPerlinSpheres => two_perlin_spheres(
            aspect_ratio,
            image_width,
            image_height,
            samples_per_pixel,
            max_depth,
        ),
        SceneType::Quads => quads(
            aspect_ratio,
            image_width,
            image_height,
            samples_per_pixel,
            max_depth,
        ),
        SceneType::SimpleLight => simple_light(
            aspect_ratio,
            image_width,
            image_height,
            samples_per_pixel,
            max_depth,
        ),
        SceneType::EmissiveGlass => emissive_glass(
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
