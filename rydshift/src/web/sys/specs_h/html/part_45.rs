// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlImageElement {
    /// `HTMLImageElement.complete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "complete"))]
    pub fn complete(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLImageElement.currentSrc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentSrc"))]
    pub fn current_src(&self) -> String {
        match self.absent {}
    }

    /// `HTMLImageElement.referrerPolicy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "referrerPolicy"))]
    pub fn referrer_policy(&self) -> String {
        match self.absent {}
    }

    /// `HTMLImageElement.referrerPolicy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "referrerPolicy"))]
    pub fn set_referrer_policy(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLImageElement.decoding`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "decoding"))]
    pub fn decoding(&self) -> String {
        match self.absent {}
    }

    /// `HTMLImageElement.decoding`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "decoding"))]
    pub fn set_decoding(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLImageElement.loading`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "loading"))]
    pub fn loading(&self) -> String {
        match self.absent {}
    }

    /// `HTMLImageElement.loading`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "loading"))]
    pub fn set_loading(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLImageElement.fetchPriority`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.fetchPriority`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fetchPriority"))]
    pub fn fetch_priority(
        &self,
        feature: crate::web::sys::features::HtmlImageElementFetchPriority,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLImageElement.fetchPriority`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.fetchPriority`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fetchPriority"))]
    pub fn set_fetch_priority(
        &self,
        feature: crate::web::sys::features::HtmlImageElementFetchPriority,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
