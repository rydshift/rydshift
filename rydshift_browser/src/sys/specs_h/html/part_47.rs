// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlImageElement {
    /// `HTMLImageElement.complete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "complete"))]
    pub fn complete(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLImageElement.currentSrc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "currentSrc"))]
    pub fn current_src(&self) -> String {
        match self.absent {}
    }

    /// `HTMLImageElement.referrerPolicy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "referrerPolicy"))]
    pub fn referrer_policy(&self) -> String {
        match self.absent {}
    }

    /// `HTMLImageElement.referrerPolicy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "referrerPolicy"))]
    pub fn set_referrer_policy(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLImageElement.decoding`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "decoding"))]
    pub fn decoding(&self) -> String {
        match self.absent {}
    }

    /// `HTMLImageElement.decoding`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "decoding"))]
    pub fn set_decoding(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLImageElement.loading`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "loading"))]
    pub fn loading(&self) -> String {
        match self.absent {}
    }

    /// `HTMLImageElement.loading`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "loading"))]
    pub fn set_loading(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLImageElement.fetchPriority`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.fetchPriority`).
    #[cfg_attr(rydshift, rydshift::host(getter = "fetchPriority"))]
    pub fn fetch_priority(
        &self,
        feature: crate::features::HtmlImageElementFetchPriority,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLImageElement.fetchPriority`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.fetchPriority`).
    #[cfg_attr(rydshift, rydshift::host(setter = "fetchPriority"))]
    pub fn set_fetch_priority(
        &self,
        feature: crate::features::HtmlImageElementFetchPriority,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl HtmlImageElement {
    /// `HTMLImageElement.decode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "decode", throws, promise))]
    pub fn decode(&self) -> Promised<Result<(), EncodingError>> {
        match self.absent {}
    }

    /// `HTMLImageElement.name`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.name`).
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self, feature: crate::features::HtmlImageElementName) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLImageElement.name`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.name`).
    #[cfg_attr(rydshift, rydshift::host(setter = "name"))]
    pub fn set_name(&self, feature: crate::features::HtmlImageElementName, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLImageElement.lowsrc`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.lowsrc`).
    #[cfg_attr(rydshift, rydshift::host(getter = "lowsrc"))]
    pub fn lowsrc(&self, feature: crate::features::HtmlImageElementLowsrc) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLImageElement.lowsrc`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.lowsrc`).
    #[cfg_attr(rydshift, rydshift::host(setter = "lowsrc"))]
    pub fn set_lowsrc(&self, feature: crate::features::HtmlImageElementLowsrc, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLImageElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.align`).
    #[cfg_attr(rydshift, rydshift::host(getter = "align"))]
    pub fn align(&self, feature: crate::features::HtmlImageElementAlign) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLImageElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.align`).
    #[cfg_attr(rydshift, rydshift::host(setter = "align"))]
    pub fn set_align(&self, feature: crate::features::HtmlImageElementAlign, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLImageElement.hspace`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.hspace`).
    #[cfg_attr(rydshift, rydshift::host(getter = "hspace"))]
    pub fn hspace(&self, feature: crate::features::HtmlImageElementHspace) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLImageElement.hspace`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.hspace`).
    #[cfg_attr(rydshift, rydshift::host(setter = "hspace"))]
    pub fn set_hspace(&self, feature: crate::features::HtmlImageElementHspace, value: u32) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLImageElement.vspace`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.vspace`).
    #[cfg_attr(rydshift, rydshift::host(getter = "vspace"))]
    pub fn vspace(&self, feature: crate::features::HtmlImageElementVspace) -> u32 {
        let _ = feature;
        match self.absent {}
    }
}
