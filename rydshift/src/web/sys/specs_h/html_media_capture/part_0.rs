// What `html-media-capture` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlInputElement {
    /// `HTMLInputElement.capture`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.capture`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "capture"))]
    pub fn capture(&self, feature: crate::web::sys::features::HtmlInputElementCapture) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLInputElement.capture`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.capture`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "capture"))]
    pub fn set_capture(
        &self,
        feature: crate::web::sys::features::HtmlInputElementCapture,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
