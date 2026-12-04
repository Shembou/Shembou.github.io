use std::{cell::Cell, rc::Rc};

use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::PointerEvent;

/// Tracks the pointer over the whole page, not just the canvas: the canvas sits
/// behind the page content (`z-index: -1`), so it never receives pointer events.
///
/// The position is normalised to -1..1 on both axes with +y up (centre = 0,0),
/// relative to the viewport, which is also what the fixed canvas covers.
pub struct Pointer {
    target: Rc<Cell<[f32; 2]>>,
    // Keep the JS callbacks alive for as long as the pointer is tracked.
    _on_move: Closure<dyn FnMut(PointerEvent)>,
    _on_out: Closure<dyn FnMut(PointerEvent)>,
}

impl Pointer {
    pub fn new() -> Self {
        let window = web_sys::window().expect("no window");
        let target = Rc::new(Cell::new([0.0, 0.0]));

        let on_move = {
            let target = target.clone();
            let window = window.clone();
            Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                let w = window.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1.0);
                let h = window.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(1.0);
                let x = (e.client_x() as f64 / w) * 2.0 - 1.0;
                let y = 1.0 - (e.client_y() as f64 / h) * 2.0;
                target.set([x.clamp(-1.0, 1.0) as f32, y.clamp(-1.0, 1.0) as f32]);
            })
        };

        // Pointer left the page entirely: drift back to the centre.
        let on_out = {
            let target = target.clone();
            Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
                if e.related_target().is_none() {
                    target.set([0.0, 0.0]);
                }
            })
        };

        let _ = window
            .add_event_listener_with_callback("pointermove", on_move.as_ref().unchecked_ref());
        let _ = window
            .add_event_listener_with_callback("pointerout", on_out.as_ref().unchecked_ref());

        Self {
            target,
            _on_move: on_move,
            _on_out: on_out,
        }
    }

    /// Latest raw pointer position (unsmoothed), -1..1 with +y up.
    pub fn target(&self) -> [f32; 2] {
        self.target.get()
    }
}
