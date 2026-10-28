// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlScriptElement {
    /// `HTMLScriptElement.blocking`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLScriptElement.blocking`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "blocking"))]
    pub fn blocking(
        &self,
        feature: crate::web::sys::features::HtmlScriptElementBlocking,
    ) -> DomTokenList {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLScriptElement.crossOrigin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "crossOrigin"))]
    pub fn cross_origin(&self) -> Option<String> {
        match self.absent {}
    }

    /// `HTMLScriptElement.crossOrigin`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "crossOrigin"))]
    pub fn set_cross_origin(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLScriptElement.referrerPolicy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "referrerPolicy"))]
    pub fn referrer_policy(&self) -> String {
        match self.absent {}
    }

    /// `HTMLScriptElement.referrerPolicy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "referrerPolicy"))]
    pub fn set_referrer_policy(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLScriptElement.integrity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "integrity"))]
    pub fn integrity(&self) -> String {
        match self.absent {}
    }

    /// `HTMLScriptElement.integrity`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "integrity"))]
    pub fn set_integrity(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLScriptElement.fetchPriority`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLScriptElement.fetchPriority`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fetchPriority"))]
    pub fn fetch_priority(
        &self,
        feature: crate::web::sys::features::HtmlScriptElementFetchPriority,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLScriptElement.fetchPriority`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLScriptElement.fetchPriority`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fetchPriority"))]
    pub fn set_fetch_priority(
        &self,
        feature: crate::web::sys::features::HtmlScriptElementFetchPriority,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLScriptElement.text`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "text", throws))]
    pub fn text(&self) -> Result<String, JsError> {
        match self.absent {}
    }
}

impl HtmlScriptElement {
    /// `HTMLScriptElement.text`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "text", throws))]
    pub fn set_text(&self, value: &str) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLScriptElement.supports`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "HTMLScriptElement.supports")
    )]
    pub fn supports(scope: &Window, type_: &str) -> bool {
        let _ = type_;
        match scope.absent {}
    }

    /// `HTMLScriptElement.charset`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLScriptElement.charset`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "charset"))]
    pub fn charset(&self) -> String {
        match self.absent {}
    }

    /// `HTMLScriptElement.charset`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLScriptElement.charset`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "charset"))]
    pub fn set_charset(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLScriptElement.event`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLScriptElement.event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "event"))]
    pub fn event(&self) -> String {
        match self.absent {}
    }

    /// `HTMLScriptElement.event`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLScriptElement.event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "event"))]
    pub fn set_event(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLScriptElement.htmlFor`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLScriptElement.htmlFor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "htmlFor"))]
    pub fn html_for(&self) -> String {
        match self.absent {}
    }

    /// `HTMLScriptElement.htmlFor`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLScriptElement.htmlFor`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "htmlFor"))]
    pub fn set_html_for(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
