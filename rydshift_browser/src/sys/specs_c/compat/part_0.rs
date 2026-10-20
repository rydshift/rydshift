// What `compat` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlBodyElement {
    /// `HTMLBodyElement.onorientationchange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.orientationchange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onorientationchange"))]
    pub fn onorientationchange(
        &self,
        feature: crate::features::HtmlBodyElementOnorientationchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLBodyElement.onorientationchange`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.orientationchange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onorientationchange"))]
    pub fn set_onorientationchange(
        &self,
        feature: crate::features::HtmlBodyElementOnorientationchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Window {
    /// `Window.orientation`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.orientation`).
    #[cfg_attr(rydshift, rydshift::host(getter = "orientation"))]
    pub fn orientation(&self, feature: crate::features::WindowOrientation) -> i16 {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onorientationchange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.orientationchange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onorientationchange"))]
    pub fn onorientationchange(
        &self,
        feature: crate::features::WindowOnorientationchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onorientationchange`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.orientationchange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onorientationchange"))]
    pub fn set_onorientationchange(
        &self,
        feature: crate::features::WindowOnorientationchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
