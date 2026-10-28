// What `css-sizing-4` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.requestResize`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.requestResize`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "requestResize", throws))]
    pub fn request_resize(
        &self,
        feature: crate::web::sys::features::WindowRequestResize,
    ) -> Result<(), NotAllowedError> {
        let _ = feature;
        match self.absent {}
    }
}
