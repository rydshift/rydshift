// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ShadowRoot {
    /// `ShadowRoot.setHTML`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ShadowRoot.setHTML`).
    #[cfg_attr(rydshift, rydshift::host(method = "setHTML", throws))]
    pub fn set_html(
        &self,
        feature: crate::features::ShadowRootSetHtml,
        html: &str,
    ) -> Result<(), JsError> {
        let _ = (feature, html);
        match self.absent {}
    }

    /// `ShadowRoot.setHTML`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ShadowRoot.setHTML`).
    #[cfg_attr(rydshift, rydshift::host(method = "setHTML", throws))]
    pub fn set_html_with_options(
        &self,
        feature: crate::features::ShadowRootSetHtml,
        html: &str,
        options: &SetHtmlOptions,
    ) -> Result<(), JsError> {
        let _ = (feature, html, options);
        match self.absent {}
    }

    /// `ShadowRoot.setHTMLUnsafe`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.setHTMLUnsafe`).
    #[cfg_attr(rydshift, rydshift::host(method = "setHTMLUnsafe", throws))]
    pub fn set_html_unsafe(
        &self,
        feature: crate::features::ShadowRootSetHtmlUnsafe,
        html: TrustedHtmlOrString,
    ) -> Result<(), JsError> {
        let _ = (feature, html);
        match self.absent {}
    }

    /// `ShadowRoot.setHTMLUnsafe`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.setHTMLUnsafe`).
    #[cfg_attr(rydshift, rydshift::host(method = "setHTMLUnsafe", throws))]
    pub fn set_html_unsafe_with_options(
        &self,
        feature: crate::features::ShadowRootSetHtmlUnsafe,
        html: TrustedHtmlOrString,
        options: &SetHtmlUnsafeOptions,
    ) -> Result<(), JsError> {
        let _ = (feature, html, options);
        match self.absent {}
    }

    /// `ShadowRoot.getHTML`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.getHTML`).
    #[cfg_attr(rydshift, rydshift::host(method = "getHTML"))]
    pub fn get_html(&self, feature: crate::features::ShadowRootGetHtml) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `ShadowRoot.getHTML`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.getHTML`).
    #[cfg_attr(rydshift, rydshift::host(method = "getHTML"))]
    pub fn get_html_with_options(
        &self,
        feature: crate::features::ShadowRootGetHtml,
        options: &GetHtmlOptions,
    ) -> String {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `ShadowRoot.innerHTML`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "innerHTML"))]
    pub fn inner_html(&self) -> TrustedHtmlOrString {
        match self.absent {}
    }

    /// `ShadowRoot.innerHTML`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "innerHTML"))]
    pub fn set_inner_html(&self, value: TrustedHtmlOrString) {
        let _ = value;
        match self.absent {}
    }

    /// `ShadowRoot.activeElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "activeElement"))]
    pub fn active_element(&self) -> Option<Element> {
        match self.absent {}
    }
}
