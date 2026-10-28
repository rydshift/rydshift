// What `webxr-gamepads-module` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrInputSource {
    /// `XRInputSource.gamepad`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSource.gamepad`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "gamepad"))]
    pub fn gamepad(&self) -> Option<Gamepad> {
        match self.absent {}
    }
}
