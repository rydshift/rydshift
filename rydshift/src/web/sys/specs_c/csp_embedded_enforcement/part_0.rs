// What `csp-embedded-enforcement` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmliFrameElement {
    /// `HTMLIFrameElement.csp`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLIFrameElement.csp`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "csp"))]
    pub fn csp(&self, feature: crate::web::sys::features::HtmliFrameElementCsp) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLIFrameElement.csp`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLIFrameElement.csp`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "csp"))]
    pub fn set_csp(&self, feature: crate::web::sys::features::HtmliFrameElementCsp, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }
}
