// What `window-management` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ScreenDetailed {
    /// `ScreenDetailed.availLeft`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.availLeft`).
    #[cfg_attr(rydshift, rydshift::host(getter = "availLeft"))]
    pub fn avail_left(&self) -> i32 {
        match self.absent {}
    }

    /// `ScreenDetailed.availTop`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.availTop`).
    #[cfg_attr(rydshift, rydshift::host(getter = "availTop"))]
    pub fn avail_top(&self) -> i32 {
        match self.absent {}
    }

    /// `ScreenDetailed.left`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.left`).
    #[cfg_attr(rydshift, rydshift::host(getter = "left"))]
    pub fn left(&self) -> i32 {
        match self.absent {}
    }

    /// `ScreenDetailed.top`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.top`).
    #[cfg_attr(rydshift, rydshift::host(getter = "top"))]
    pub fn top(&self) -> i32 {
        match self.absent {}
    }

    /// `ScreenDetailed.isPrimary`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.isPrimary`).
    #[cfg_attr(rydshift, rydshift::host(getter = "isPrimary"))]
    pub fn is_primary(&self) -> bool {
        match self.absent {}
    }

    /// `ScreenDetailed.isInternal`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.isInternal`).
    #[cfg_attr(rydshift, rydshift::host(getter = "isInternal"))]
    pub fn is_internal(&self) -> bool {
        match self.absent {}
    }

    /// `ScreenDetailed.devicePixelRatio`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.devicePixelRatio`).
    #[cfg_attr(rydshift, rydshift::host(getter = "devicePixelRatio"))]
    pub fn device_pixel_ratio(&self) -> f32 {
        match self.absent {}
    }

    /// `ScreenDetailed.label`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed.label`).
    #[cfg_attr(rydshift, rydshift::host(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }
}

impl Window {
    /// `Window.getScreenDetails`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.getScreenDetails`).
    #[cfg_attr(rydshift, rydshift::host(method = "getScreenDetails", throws, promise))]
    pub fn get_screen_details(
        &self,
        feature: crate::features::WindowGetScreenDetails,
    ) -> Promised<Result<EventTarget, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.setResizable`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.Window.setResizable`).
    #[cfg_attr(rydshift, rydshift::host(method = "setResizable", throws, promise))]
    pub fn set_resizable(
        &self,
        feature: crate::features::WindowSetResizable,
        resizable: bool,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, resizable);
        match self.absent {}
    }
}

impl Screen {
    /// `Screen.isExtended`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Screen.isExtended`).
    #[cfg_attr(rydshift, rydshift::host(getter = "isExtended"))]
    pub fn is_extended(&self, feature: crate::features::ScreenIsExtended) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Screen.onchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Screen.change_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onchange"))]
    pub fn onchange(&self, feature: crate::features::ScreenOnchange) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Screen.onchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Screen.change_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onchange"))]
    pub fn set_onchange(
        &self,
        feature: crate::features::ScreenOnchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
