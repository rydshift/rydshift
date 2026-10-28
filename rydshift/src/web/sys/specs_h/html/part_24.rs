// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlElement {
    /// `HTMLElement.onmouseover`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseover"))]
    pub fn onmouseover(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onmouseover`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseover"))]
    pub fn set_onmouseover(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onmouseup`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseup"))]
    pub fn onmouseup(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onmouseup`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseup"))]
    pub fn set_onmouseup(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onpaste`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpaste"))]
    pub fn onpaste(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onpaste`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpaste"))]
    pub fn set_onpaste(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onscroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onscroll"))]
    pub fn onscroll(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onscroll`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onscroll"))]
    pub fn set_onscroll(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onscrollend`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.scrollend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onscrollend"))]
    pub fn onscrollend(
        &self,
        feature: crate::web::sys::features::HtmlElementOnscrollend,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.onscrollend`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.scrollend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onscrollend"))]
    pub fn set_onscrollend(
        &self,
        feature: crate::web::sys::features::HtmlElementOnscrollend,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl HtmlElement {
    /// `HTMLElement.onsecuritypolicyviolation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onsecuritypolicyviolation"))]
    pub fn onsecuritypolicyviolation(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onsecuritypolicyviolation`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onsecuritypolicyviolation"))]
    pub fn set_onsecuritypolicyviolation(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.ontoggle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ontoggle"))]
    pub fn ontoggle(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.ontoggle`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ontoggle"))]
    pub fn set_ontoggle(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onwheel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onwheel"))]
    pub fn onwheel(&self, feature: crate::web::sys::features::HtmlElementOnwheel) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.onwheel`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onwheel"))]
    pub fn set_onwheel(
        &self,
        feature: crate::web::sys::features::HtmlElementOnwheel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLElement.contentEditable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "contentEditable"))]
    pub fn content_editable(&self) -> String {
        match self.absent {}
    }

    /// `HTMLElement.contentEditable`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "contentEditable"))]
    pub fn set_content_editable(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.enterKeyHint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "enterKeyHint"))]
    pub fn enter_key_hint(&self) -> String {
        match self.absent {}
    }

    /// `HTMLElement.enterKeyHint`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "enterKeyHint"))]
    pub fn set_enter_key_hint(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
