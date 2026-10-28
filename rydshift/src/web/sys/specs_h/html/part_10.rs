// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.fgColor`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fgColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fgColor"))]
    pub fn fg_color(&self, feature: crate::web::sys::features::DocumentFgColor) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.fgColor`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fgColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fgColor"))]
    pub fn set_fg_color(&self, feature: crate::web::sys::features::DocumentFgColor, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.linkColor`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.linkColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "linkColor"))]
    pub fn link_color(&self, feature: crate::web::sys::features::DocumentLinkColor) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.linkColor`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.linkColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "linkColor"))]
    pub fn set_link_color(
        &self,
        feature: crate::web::sys::features::DocumentLinkColor,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.vlinkColor`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.vlinkColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "vlinkColor"))]
    pub fn vlink_color(&self, feature: crate::web::sys::features::DocumentVlinkColor) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.vlinkColor`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.vlinkColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "vlinkColor"))]
    pub fn set_vlink_color(
        &self,
        feature: crate::web::sys::features::DocumentVlinkColor,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.alinkColor`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.alinkColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "alinkColor"))]
    pub fn alink_color(&self, feature: crate::web::sys::features::DocumentAlinkColor) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.alinkColor`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.alinkColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "alinkColor"))]
    pub fn set_alink_color(
        &self,
        feature: crate::web::sys::features::DocumentAlinkColor,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.bgColor`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.bgColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "bgColor"))]
    pub fn bg_color(&self, feature: crate::web::sys::features::DocumentBgColor) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.bgColor`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.bgColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "bgColor"))]
    pub fn set_bg_color(&self, feature: crate::web::sys::features::DocumentBgColor, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }
}
