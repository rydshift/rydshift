// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlLinkElement {
    /// `HTMLLinkElement.media`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "media"))]
    pub fn set_media(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLLinkElement.integrity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "integrity"))]
    pub fn integrity(&self) -> String {
        match self.absent {}
    }

    /// `HTMLLinkElement.integrity`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "integrity"))]
    pub fn set_integrity(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLLinkElement.hreflang`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hreflang"))]
    pub fn hreflang(&self) -> String {
        match self.absent {}
    }

    /// `HTMLLinkElement.hreflang`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "hreflang"))]
    pub fn set_hreflang(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLLinkElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLLinkElement.type`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "type"))]
    pub fn set_type_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLLinkElement.sizes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sizes"))]
    pub fn sizes(&self) -> DomTokenList {
        match self.absent {}
    }

    /// `HTMLLinkElement.imageSrcset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "imageSrcset"))]
    pub fn image_srcset(&self) -> String {
        match self.absent {}
    }

    /// `HTMLLinkElement.imageSrcset`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "imageSrcset"))]
    pub fn set_image_srcset(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlLinkElement {
    /// `HTMLLinkElement.imageSizes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "imageSizes"))]
    pub fn image_sizes(&self) -> String {
        match self.absent {}
    }

    /// `HTMLLinkElement.imageSizes`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "imageSizes"))]
    pub fn set_image_sizes(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLLinkElement.referrerPolicy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "referrerPolicy"))]
    pub fn referrer_policy(&self) -> String {
        match self.absent {}
    }

    /// `HTMLLinkElement.referrerPolicy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "referrerPolicy"))]
    pub fn set_referrer_policy(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLLinkElement.blocking`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLLinkElement.blocking`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "blocking"))]
    pub fn blocking(
        &self,
        feature: crate::web::sys::features::HtmlLinkElementBlocking,
    ) -> DomTokenList {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLLinkElement.disabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "disabled"))]
    pub fn disabled(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLLinkElement.disabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "disabled"))]
    pub fn set_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLLinkElement.fetchPriority`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLLinkElement.fetchPriority`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fetchPriority"))]
    pub fn fetch_priority(
        &self,
        feature: crate::web::sys::features::HtmlLinkElementFetchPriority,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLLinkElement.fetchPriority`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLLinkElement.fetchPriority`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fetchPriority"))]
    pub fn set_fetch_priority(
        &self,
        feature: crate::web::sys::features::HtmlLinkElementFetchPriority,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLLinkElement.charset`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLLinkElement.charset`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "charset"))]
    pub fn charset(&self) -> String {
        match self.absent {}
    }
}
