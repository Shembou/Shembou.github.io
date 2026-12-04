mod app;
mod pointer;
mod state;

use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use winit::event_loop::EventLoop;
use winit::platform::web::EventLoopExtWebSys;

use crate::app::App;

/// Entry point called from JS: takes ownership of `canvas` and starts rendering into it.
///
/// winit only allows one `EventLoop` per page, so call this once.
#[wasm_bindgen]
pub fn start(canvas: HtmlCanvasElement) -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    // Ignore the error if a logger was already installed.
    let _ = console_log::init_with_level(log::Level::Info);

    let event_loop = EventLoop::with_user_event()
        .build()
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    let app = App::new(&event_loop, canvas);
    // Non-blocking on the web: hands control back to the browser.
    event_loop.spawn_app(app);
    Ok(())
}
