//! Animation frames: a callback before the window's next repaint, cancelled with its guard.

use crate::web::Error;
use crate::web::host::JsFunction;
use crate::web::sys::Window;

/// A request for the next animation frame. Dropping it cancels the request; `forget` keeps it.
pub struct AnimationFrame {
    window: Window,
    handle: u32,
    function: Option<JsFunction>,
}

impl AnimationFrame {
    /// Calls `callback` with the frame's timestamp, in milliseconds, before the next repaint.
    pub fn request(
        window: &Window,
        callback: impl FnOnce(f64) + 'static,
    ) -> Result<AnimationFrame, Error> {
        let closure: Box<dyn FnOnce(f64)> = Box::new(callback);
        let function = JsFunction::wrap(window, closure);
        let handle = match window.request_animation_frame(&function) {
            Ok(handle) => handle,
            Err(error) => {
                function.revoke();
                return Err(error.into());
            }
        };
        Ok(AnimationFrame {
            window: window.clone(),
            handle,
            function: Some(function),
        })
    }

    /// Lets the frame's callback run whatever happens to the guard.
    pub fn forget(mut self) {
        self.function = None;
    }
}

impl Drop for AnimationFrame {
    fn drop(&mut self) {
        if let Some(function) = self.function.take() {
            // It throws where requesting one would have, and requesting this one did not.
            if let Err(error) = self.window.cancel_animation_frame(self.handle) {
                let message = format!("cancelAnimationFrame failed: {}", Error::from(error));
                crate::web::console::error(self.window.as_global(), &message);
            }
            function.revoke();
        }
    }
}
