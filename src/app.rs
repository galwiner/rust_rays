use crate::{
    camera::Camera,
    hittable_list::HittableList,
    material::{Dielectric, Lambertian, Metal},
    sphere::Sphere,
};
use glam::DVec3;
use leptos::*;
use rand::Rng;
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

#[component]
pub fn App() -> impl IntoView {
    // UI State Signals
    let (vfov, set_vfov) = create_signal(20.0);
    let (samples, set_samples) = create_signal(10); // Lower default for web
    let (depth, set_depth) = create_signal(10);
    let (metal_fuzz, set_metal_fuzz) = create_signal(0.1);
    let (dielectric_ir, set_dielectric_ir) = create_signal(1.5);

    // UI status indicators
    let (rendering, set_rendering) = create_signal(false);
    let (progress, set_progress) = create_signal(0.0);

    let render_image = move |_| {
        // Prevent clicking while already rendering
        if rendering.get() {
            return;
        }

        set_rendering.set(true);
        set_progress.set(0.0);

        // Spawn a local async task so we can yield control back to the browser
        spawn_local(async move {
            let width = 400;
            let aspect_ratio = 16.0 / 9.0;
            let height = ((width as f64 / aspect_ratio) as u32).max(1);

            // Build World
            let mut world = HittableList::new();
            let mut rng = rand::thread_rng();

            // Ground
            world.add(Box::new(Sphere::new(
                DVec3::new(0.0, -1000.0, 0.0),
                1000.0,
                Lambertian::from_color(DVec3::new(0.5, 0.5, 0.5)),
            )));

            // 25 Random Spheres
            for a in -2..3 {
                for b in -2..3 {
                    let choose_mat: f64 = rng.gen();
                    let center = DVec3::new(
                        a as f64 + 0.9 * rng.gen::<f64>(),
                        0.2,
                        b as f64 + 0.9 * rng.gen::<f64>(),
                    );

                    if (center - DVec3::new(4.0, 0.2, 0.0)).length() > 0.9 {
                        if choose_mat < 0.6 {
                            // Diffuse - these will move!
                            let albedo = DVec3::new(rng.gen(), rng.gen(), rng.gen());
                            let center2 = center + DVec3::new(0.0, rng.gen_range(0.0..2.5), 0.0);
                            world.add(Box::new(Sphere::new_moving(
                                center,
                                center2,
                                0.2,
                                Lambertian::from_color(albedo),
                            )));
                        } else if choose_mat < 0.85 {
                            // Metal - static
                            let albedo = DVec3::new(
                                rng.gen_range(0.5..1.0),
                                rng.gen_range(0.5..1.0),
                                rng.gen_range(0.5..1.0),
                            );
                            world.add(Box::new(Sphere::new(
                                center,
                                0.2,
                                Metal::new(albedo, metal_fuzz.get_untracked()),
                            )));
                        } else {
                            // Glass - static
                            world.add(Box::new(Sphere::new(
                                center,
                                0.2,
                                Dielectric::new(dielectric_ir.get_untracked()),
                            )));
                        }
                    }
                }
            }

            // Three large central spheres
            world.add(Box::new(Sphere::new(
                DVec3::new(0.0, 1.0, 0.0),
                1.0,
                Dielectric::new(dielectric_ir.get_untracked()),
            )));
            world.add(Box::new(Sphere::new(
                DVec3::new(-4.0, 1.0, 0.0),
                1.0,
                Lambertian::from_color(DVec3::new(0.4, 0.2, 0.1)),
            )));
            world.add(Box::new(Sphere::new(
                DVec3::new(4.0, 1.0, 0.0),
                1.0,
                Metal::new(DVec3::new(0.7, 0.6, 0.5), metal_fuzz.get_untracked()),
            )));

            let cam = Camera::new(
                DVec3::new(13.0, 2.0, 3.0),
                DVec3::new(0.0, 0.0, 0.0),
                DVec3::new(0.0, 1.0, 0.0),
                vfov.get_untracked(),
                aspect_ratio,
                0.1,  // aperture
                10.0, // focus dist
                width,
                height,
                samples.get_untracked(),
                depth.get_untracked(),
            );

            // Get canvas reference
            let document = web_sys::window().unwrap().document().unwrap();
            let canvas = document.get_element_by_id("render-canvas").unwrap();
            let canvas: HtmlCanvasElement = canvas.dyn_into().unwrap();
            let context = canvas
                .get_context("2d")
                .unwrap()
                .unwrap()
                .dyn_into::<CanvasRenderingContext2d>()
                .unwrap();

            // Clear canvas before starting new render
            context.clear_rect(0.0, 0.0, width as f64, height as f64);

            // Render loop: one scanline at a time
            let bvh = crate::bvh::BvhNode::build(world.into_objects(), 0.0, 1.0);
            for j in (0..height).rev() {
                // Compute the colors for this specific scanline
                let rgba_data = cam.render_scanline_rgba(&*bvh, j);

                let clamped = Clamped(rgba_data.as_slice());
                let image_data =
                    ImageData::new_with_u8_clamped_array_and_sh(clamped, width, 1).unwrap();

                // Draw to the HTML Canvas. Note that Web Canvas Y=0 is top, Y=height-1 is bottom.
                let canvas_y = height - 1 - j;
                context.put_image_data(&image_data, 0.0, canvas_y as f64).unwrap();

                // Calculate progress
                let p = ((height - j) as f64 / height as f64) * 100.0;
                set_progress.set(p);

                // Yield to the browser's event loop so it can paint the row and update the progress bar.
                gloo_timers::future::sleep(std::time::Duration::from_millis(0)).await;
            }

            // Finish rendering
            set_rendering.set(false);
            set_progress.set(100.0);
        });
    };

    view! {
        <div style="font-family: sans-serif; max-width: 800px; margin: 0 auto; padding: 20px;">
            <h1>"Rust Ray Tracer - Wasm Edition"</h1>

            <div style="display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin-bottom: 20px;">
                <label>"VFOV: "</label>
                <input type="number" on:input=move |ev| set_vfov.set(event_target_value(&ev).parse().unwrap_or(20.0)) prop:value=vfov />

                <label>"Samples per pixel: "</label>
                <input type="number" on:input=move |ev| set_samples.set(event_target_value(&ev).parse().unwrap_or(10)) prop:value=samples />

                <label>"Max Depth: "</label>
                <input type="number" on:input=move |ev| set_depth.set(event_target_value(&ev).parse().unwrap_or(10)) prop:value=depth />

                <label>"Metal Fuzz: "</label>
                <input type="number" step="0.1" on:input=move |ev| set_metal_fuzz.set(event_target_value(&ev).parse().unwrap_or(0.1)) prop:value=metal_fuzz />

                <label>"Dielectric Index of Refraction: "</label>
                <input type="number" step="0.1" on:input=move |ev| set_dielectric_ir.set(event_target_value(&ev).parse().unwrap_or(1.5)) prop:value=dielectric_ir />
            </div>

            <div style="margin-bottom: 20px;">
                <button
                    on:click=render_image
                    disabled=rendering
                    style="padding: 10px 20px; font-size: 16px; margin-right: 20px; cursor: pointer;"
                >
                    {move || if rendering.get() { "Rendering..." } else { "Render Scene" }}
                </button>

                <span style="font-size: 16px; font-weight: bold;">
                    {move || format!("Progress: {:.1}%", progress.get())}
                </span>

                <div style="width: 100%; height: 20px; background-color: #eee; border-radius: 10px; margin-top: 10px; overflow: hidden; border: 1px solid #ccc;">
                    <div style=move || format!("height: 100%; background-color: #4CAF50; width: {}%; transition: width 0.1s ease-out;", progress.get())></div>
                </div>
            </div>

            <div style="border: 1px solid #ccc; display: inline-block;">
                <canvas id="render-canvas" width="400" height="225" style="display: block; background: #000;"></canvas>
            </div>
        </div>
    }
}
