// What `anonymous-iframe` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmliFrameElement {
    /// `HTMLIFrameElement.credentialless`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLIFrameElement.credentialless`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "credentialless"))]
    pub fn credentialless(
        &self,
        feature: crate::web::sys::features::HtmliFrameElementCredentialless,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLIFrameElement.credentialless`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLIFrameElement.credentialless`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "credentialless"))]
    pub fn set_credentialless(
        &self,
        feature: crate::web::sys::features::HtmliFrameElementCredentialless,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Window {
    /// `Window.credentialless`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.credentialless`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "credentialless"))]
    pub fn credentialless(&self, feature: crate::web::sys::features::WindowCredentialless) -> bool {
        let _ = feature;
        match self.absent {}
    }
}
