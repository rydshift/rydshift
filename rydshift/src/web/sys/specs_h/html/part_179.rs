// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MathMlElement {
    /// `MathMLElement.onmouseup`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseup"))]
    pub fn onmouseup(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onmouseup`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseup"))]
    pub fn set_onmouseup(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.onpaste`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpaste"))]
    pub fn onpaste(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onpaste`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpaste"))]
    pub fn set_onpaste(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.onscroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onscroll"))]
    pub fn onscroll(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onscroll`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onscroll"))]
    pub fn set_onscroll(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.onscrollend`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.scrollend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onscrollend"))]
    pub fn onscrollend(
        &self,
        feature: crate::web::sys::features::MathMlElementOnscrollend,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.onscrollend`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.scrollend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onscrollend"))]
    pub fn set_onscrollend(
        &self,
        feature: crate::web::sys::features::MathMlElementOnscrollend,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MathMLElement.onsecuritypolicyviolation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onsecuritypolicyviolation"))]
    pub fn onsecuritypolicyviolation(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onsecuritypolicyviolation`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onsecuritypolicyviolation"))]
    pub fn set_onsecuritypolicyviolation(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl MathMlElement {
    /// `MathMLElement.onwheel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onwheel"))]
    pub fn onwheel(&self, feature: crate::web::sys::features::MathMlElementOnwheel) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.onwheel`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onwheel"))]
    pub fn set_onwheel(
        &self,
        feature: crate::web::sys::features::MathMlElementOnwheel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MathMLElement.dataset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dataset"))]
    pub fn dataset(&self) -> DomStringMap {
        match self.absent {}
    }

    /// `MathMLElement.nonce`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MathMLElement.nonce`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "nonce"))]
    pub fn nonce(&self, feature: crate::web::sys::features::MathMlElementNonce) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.nonce`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MathMLElement.nonce`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "nonce"))]
    pub fn set_nonce(&self, feature: crate::web::sys::features::MathMlElementNonce, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MathMLElement.autofocus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "autofocus"))]
    pub fn autofocus(&self) -> bool {
        match self.absent {}
    }

    /// `MathMLElement.autofocus`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "autofocus", throws))]
    pub fn set_autofocus(&self, value: bool) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.tabIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "tabIndex"))]
    pub fn tab_index(&self) -> i32 {
        match self.absent {}
    }

    /// `MathMLElement.tabIndex`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "tabIndex", throws))]
    pub fn set_tab_index(&self, value: i32) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.focus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "focus"))]
    pub fn focus(&self) {
        match self.absent {}
    }
}

impl MathMlElement {
    /// `MathMLElement.focus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "focus"))]
    pub fn focus_with_options(&self, options: &FocusOptions) {
        let _ = options;
        match self.absent {}
    }

    /// `MathMLElement.blur`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blur", throws))]
    pub fn blur(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}
