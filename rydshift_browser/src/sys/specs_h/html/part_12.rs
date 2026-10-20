// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.onmouseleave`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmouseleave"))]
    pub fn set_onmouseleave(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onmousemove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmousemove"))]
    pub fn onmousemove(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onmousemove`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmousemove"))]
    pub fn set_onmousemove(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onmouseout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmouseout"))]
    pub fn onmouseout(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onmouseout`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmouseout"))]
    pub fn set_onmouseout(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onmouseover`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmouseover"))]
    pub fn onmouseover(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onmouseover`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmouseover"))]
    pub fn set_onmouseover(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onmouseup`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmouseup"))]
    pub fn onmouseup(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onmouseup`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmouseup"))]
    pub fn set_onmouseup(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onpaste`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpaste"))]
    pub fn onpaste(&self) -> JsValue {
        match self.absent {}
    }
}

impl Document {
    /// `Document.onpaste`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpaste"))]
    pub fn set_onpaste(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onscroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onscroll"))]
    pub fn onscroll(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onscroll`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onscroll"))]
    pub fn set_onscroll(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onscrollend`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.scrollend_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onscrollend"))]
    pub fn onscrollend(&self, feature: crate::features::DocumentOnscrollend) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onscrollend`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.scrollend_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onscrollend"))]
    pub fn set_onscrollend(
        &self,
        feature: crate::features::DocumentOnscrollend,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.onsecuritypolicyviolation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onsecuritypolicyviolation"))]
    pub fn onsecuritypolicyviolation(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onsecuritypolicyviolation`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onsecuritypolicyviolation"))]
    pub fn set_onsecuritypolicyviolation(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onwheel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onwheel"))]
    pub fn onwheel(&self, feature: crate::features::DocumentOnwheel) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onwheel`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onwheel"))]
    pub fn set_onwheel(
        &self,
        feature: crate::features::DocumentOnwheel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
