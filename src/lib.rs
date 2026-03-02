pub mod scenes;

pub mod texture;

pub mod aabb;
pub mod app;
pub mod bvh;
pub mod camera;
pub mod hittable;
pub mod hittable_list;
pub mod material;
pub mod perlin;
pub mod quad;
pub mod ray;
pub mod sphere;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    leptos::mount_to_body(|| leptos::view! { <app::App/> })
}
