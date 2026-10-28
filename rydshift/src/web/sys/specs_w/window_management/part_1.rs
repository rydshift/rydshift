// What `window-management` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ScreenDetailed {
    /// `ScreenDetailed.availLeft`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.availLeft`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "availLeft"))]
    pub fn avail_left(&self) -> i32 {
        match self.absent {}
    }

    /// `ScreenDetailed.availTop`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.availTop`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "availTop"))]
    pub fn avail_top(&self) -> i32 {
        match self.absent {}
    }

    /// `ScreenDetailed.left`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.left`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "left"))]
    pub fn left(&self) -> i32 {
        match self.absent {}
    }

    /// `ScreenDetailed.top`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.top`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "top"))]
    pub fn top(&self) -> i32 {
        match self.absent {}
    }

    /// `ScreenDetailed.isPrimary`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.isPrimary`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isPrimary"))]
    pub fn is_primary(&self) -> bool {
        match self.absent {}
    }

    /// `ScreenDetailed.isInternal`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.isInternal`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isInternal"))]
    pub fn is_internal(&self) -> bool {
        match self.absent {}
    }

    /// `ScreenDetailed.devicePixelRatio`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.devicePixelRatio`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "devicePixelRatio"))]
    pub fn device_pixel_ratio(&self) -> f32 {
        match self.absent {}
    }

    /// `ScreenDetailed.label`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }
}
