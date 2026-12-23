mod art;
mod databank;
mod input;
mod model;
mod portal;
mod style;
mod transport;

#[path = "../../portal-preview/src/calendar.rs"]
mod calendar;
#[path = "../../portal-preview/src/sample_data.rs"]
mod sample_data;

#[rustfmt::skip]
#[allow(dead_code, unused_imports, clippy::all)]
#[path = "../../../packages/generated/rust/mod.rs"]
mod bindings;

pub use art::PortalArt;
pub use portal::open;
pub use transport::Config;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    let trace = web_sys::window()
        .and_then(|window| window.location().search().ok())
        .is_some_and(|query| query == "?trace");
    gpui_platform::web_init();
    gpui_platform::single_threaded_web()
        .with_assets(PortalArt)
        .run(move |cx| open(cx, None, trace));
}
