// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlAreaElement {
    /// `HTMLAreaElement.alt`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "alt"))]
    pub fn alt(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.alt`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "alt"))]
    pub fn set_alt(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.coords`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "coords"))]
    pub fn coords(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.coords`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "coords"))]
    pub fn set_coords(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.shape`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "shape"))]
    pub fn shape(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.shape`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "shape"))]
    pub fn set_shape(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.download`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "download"))]
    pub fn download(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.download`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "download"))]
    pub fn set_download(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.ping`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLAreaElement.ping`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ping"))]
    pub fn ping(&self, feature: crate::features::HtmlAreaElementPing) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLAreaElement.ping`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLAreaElement.ping`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ping"))]
    pub fn set_ping(&self, feature: crate::features::HtmlAreaElementPing, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl HtmlAreaElement {
    /// `HTMLAreaElement.rel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "rel"))]
    pub fn rel(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.rel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "rel"))]
    pub fn set_rel(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.relList`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "relList"))]
    pub fn rel_list(&self) -> DomTokenList {
        match self.absent {}
    }

    /// `HTMLAreaElement.referrerPolicy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "referrerPolicy"))]
    pub fn referrer_policy(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.referrerPolicy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "referrerPolicy"))]
    pub fn set_referrer_policy(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.noHref`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAreaElement.noHref`).
    #[cfg_attr(rydshift, rydshift::host(getter = "noHref"))]
    pub fn no_href(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLAreaElement.noHref`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAreaElement.noHref`).
    #[cfg_attr(rydshift, rydshift::host(setter = "noHref"))]
    pub fn set_no_href(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAreaElement.origin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "origin"))]
    pub fn origin(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.protocol`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "protocol"))]
    pub fn protocol(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAreaElement.protocol`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "protocol"))]
    pub fn set_protocol(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
