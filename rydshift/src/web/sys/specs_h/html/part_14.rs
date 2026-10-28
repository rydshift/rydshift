// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.onpaste`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpaste"))]
    pub fn set_onpaste(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onscroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onscroll"))]
    pub fn onscroll(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onscroll`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onscroll"))]
    pub fn set_onscroll(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onscrollend`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.scrollend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onscrollend"))]
    pub fn onscrollend(&self, feature: crate::web::sys::features::DocumentOnscrollend) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onscrollend`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.scrollend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onscrollend"))]
    pub fn set_onscrollend(
        &self,
        feature: crate::web::sys::features::DocumentOnscrollend,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.onsecuritypolicyviolation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onsecuritypolicyviolation"))]
    pub fn onsecuritypolicyviolation(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onsecuritypolicyviolation`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onsecuritypolicyviolation"))]
    pub fn set_onsecuritypolicyviolation(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onwheel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onwheel"))]
    pub fn onwheel(&self, feature: crate::web::sys::features::DocumentOnwheel) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onwheel`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onwheel"))]
    pub fn set_onwheel(
        &self,
        feature: crate::web::sys::features::DocumentOnwheel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl ShadowRoot {
    /// `ShadowRoot.setHTML`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ShadowRoot.setHTML`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setHTML", throws))]
    pub fn set_html(
        &self,
        feature: crate::web::sys::features::ShadowRootSetHtml,
        html: &str,
    ) -> Result<(), JsError> {
        let _ = (feature, html);
        match self.absent {}
    }

    /// `ShadowRoot.setHTML`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ShadowRoot.setHTML`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setHTML", throws))]
    pub fn set_html_with_options(
        &self,
        feature: crate::web::sys::features::ShadowRootSetHtml,
        html: &str,
        options: &SetHtmlOptions,
    ) -> Result<(), JsError> {
        let _ = (feature, html, options);
        match self.absent {}
    }

    /// `ShadowRoot.setHTMLUnsafe`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.setHTMLUnsafe`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setHTMLUnsafe", throws))]
    pub fn set_html_unsafe(
        &self,
        feature: crate::web::sys::features::ShadowRootSetHtmlUnsafe,
        html: TrustedHtmlOrString,
    ) -> Result<(), JsError> {
        let _ = (feature, html);
        match self.absent {}
    }

    /// `ShadowRoot.setHTMLUnsafe`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.setHTMLUnsafe`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setHTMLUnsafe", throws))]
    pub fn set_html_unsafe_with_options(
        &self,
        feature: crate::web::sys::features::ShadowRootSetHtmlUnsafe,
        html: TrustedHtmlOrString,
        options: &SetHtmlUnsafeOptions,
    ) -> Result<(), JsError> {
        let _ = (feature, html, options);
        match self.absent {}
    }

    /// `ShadowRoot.getHTML`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.getHTML`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getHTML"))]
    pub fn get_html(&self, feature: crate::web::sys::features::ShadowRootGetHtml) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `ShadowRoot.getHTML`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.getHTML`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getHTML"))]
    pub fn get_html_with_options(
        &self,
        feature: crate::web::sys::features::ShadowRootGetHtml,
        options: &GetHtmlOptions,
    ) -> String {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `ShadowRoot.innerHTML`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "innerHTML"))]
    pub fn inner_html(&self) -> TrustedHtmlOrString {
        match self.absent {}
    }

    /// `ShadowRoot.innerHTML`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "innerHTML"))]
    pub fn set_inner_html(&self, value: TrustedHtmlOrString) {
        let _ = value;
        match self.absent {}
    }

    /// `ShadowRoot.activeElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "activeElement"))]
    pub fn active_element(&self) -> Option<Element> {
        match self.absent {}
    }
}
