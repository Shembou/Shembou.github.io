use std::sync::Arc;

use web_sys::HtmlCanvasElement;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    platform::web::WindowAttributesExtWebSys,
    window::{Window, WindowId},
};

use crate::{pointer::Pointer, state::State};

pub struct App {
    canvas: Option<HtmlCanvasElement>,
    proxy: Option<EventLoopProxy<State>>,
    state: Option<State>,
    pointer: Pointer,
}

impl App {
    pub fn new(event_loop: &EventLoop<State>, canvas: HtmlCanvasElement) -> Self {
        Self {
            canvas: Some(canvas),
            proxy: Some(event_loop.create_proxy()),
            state: None,
            pointer: Pointer::new(),
        }
    }
}

impl ApplicationHandler<State> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // `resumed` can fire more than once; only create the window the first time.
        let (Some(canvas), Some(proxy)) = (self.canvas.take(), self.proxy.take()) else {
            return;
        };

        let attrs = Window::default_attributes()
            .with_canvas(Some(canvas))
            // Let the page handle scrolling/shortcuts instead of swallowing them.
            .with_prevent_default(false);
        let window = Arc::new(event_loop.create_window(attrs).expect("failed to create window"));

        // wgpu init is async on the web; finish it in a task and hand the result
        // back to the event loop via the proxy (arrives in `user_event`).
        wasm_bindgen_futures::spawn_local(async move {
            match State::new(window).await {
                Ok(state) => {
                    let _ = proxy.send_event(state);
                }
                Err(e) => log::error!("failed to initialise wgpu: {e:#}"),
            }
        });
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, mut state: State) {
        let size = state.window.inner_size();
        state.resize(size.width, size.height);
        state.window.request_redraw();
        self.state = Some(state);
    }

    fn window_event(&mut self, _event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(state) = &mut self.state else {
            return;
        };

        match event {
            WindowEvent::Resized(size) => state.resize(size.width, size.height),
            WindowEvent::RedrawRequested => {
                state.render(self.pointer.target());
                // Keep animating (driven by requestAnimationFrame under the hood).
                state.window.request_redraw();
            }
            _ => {}
        }
    }
}
