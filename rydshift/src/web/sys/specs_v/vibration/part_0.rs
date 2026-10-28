// What `vibration` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.vibrate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.vibrate`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vibrate"))]
    pub fn vibrate(
        &self,
        feature: crate::web::sys::features::NavigatorVibrate,
        pattern: VibratePattern,
    ) -> bool {
        let _ = (feature, pattern);
        match self.absent {}
    }
}
