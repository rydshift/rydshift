// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgElement {
    /// `SVGElement.onmouseout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseout"))]
    pub fn onmouseout(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onmouseout`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseout"))]
    pub fn set_onmouseout(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onmouseover`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseover"))]
    pub fn onmouseover(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onmouseover`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseover"))]
    pub fn set_onmouseover(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onmouseup`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseup"))]
    pub fn onmouseup(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onmouseup`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseup"))]
    pub fn set_onmouseup(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onpaste`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpaste"))]
    pub fn onpaste(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onpaste`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpaste"))]
    pub fn set_onpaste(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onscroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onscroll"))]
    pub fn onscroll(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onscroll`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onscroll"))]
    pub fn set_onscroll(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl SvgElement {
    /// `SVGElement.onscrollend`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.scrollend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onscrollend"))]
    pub fn onscrollend(
        &self,
        feature: crate::web::sys::features::SvgElementOnscrollend,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.onscrollend`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.scrollend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onscrollend"))]
    pub fn set_onscrollend(
        &self,
        feature: crate::web::sys::features::SvgElementOnscrollend,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGElement.onsecuritypolicyviolation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onsecuritypolicyviolation"))]
    pub fn onsecuritypolicyviolation(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onsecuritypolicyviolation`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onsecuritypolicyviolation"))]
    pub fn set_onsecuritypolicyviolation(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onwheel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onwheel"))]
    pub fn onwheel(&self, feature: crate::web::sys::features::SvgElementOnwheel) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.onwheel`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onwheel"))]
    pub fn set_onwheel(
        &self,
        feature: crate::web::sys::features::SvgElementOnwheel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGElement.dataset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dataset"))]
    pub fn dataset(&self) -> DomStringMap {
        match self.absent {}
    }

    /// `SVGElement.nonce`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "nonce"))]
    pub fn nonce(&self) -> String {
        match self.absent {}
    }

    /// `SVGElement.nonce`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "nonce"))]
    pub fn set_nonce(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.autofocus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "autofocus"))]
    pub fn autofocus(&self) -> bool {
        match self.absent {}
    }
}
