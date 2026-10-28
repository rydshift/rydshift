// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.oncopy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "oncopy"))]
    pub fn set_oncopy(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.oncut`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "oncut"))]
    pub fn oncut(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.oncut`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "oncut"))]
    pub fn set_oncut(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.ondblclick`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "ondblclick"))]
    pub fn ondblclick(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.ondblclick`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "ondblclick"))]
    pub fn set_ondblclick(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onfocus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "onfocus"))]
    pub fn onfocus(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onfocus`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "onfocus"))]
    pub fn set_onfocus(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.oninput`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "oninput"))]
    pub fn oninput(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.oninput`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "oninput"))]
    pub fn set_oninput(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onkeydown`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "onkeydown"))]
    pub fn onkeydown(&self) -> JsValue {
        match self.absent {}
    }
}

impl Document {
    /// `Document.onkeydown`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "onkeydown"))]
    pub fn set_onkeydown(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onkeypress`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
    #[cfg_attr(rydshift, rydshift::web(getter = "onkeypress"))]
    pub fn onkeypress(&self, feature: crate::features::DocumentOnkeypress) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onkeypress`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
    #[cfg_attr(rydshift, rydshift::web(setter = "onkeypress"))]
    pub fn set_onkeypress(
        &self,
        feature: crate::features::DocumentOnkeypress,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.onkeyup`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "onkeyup"))]
    pub fn onkeyup(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onkeyup`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "onkeyup"))]
    pub fn set_onkeyup(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onmousedown`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "onmousedown"))]
    pub fn onmousedown(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onmousedown`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "onmousedown"))]
    pub fn set_onmousedown(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onmouseenter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "onmouseenter"))]
    pub fn onmouseenter(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onmouseenter`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "onmouseenter"))]
    pub fn set_onmouseenter(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onmouseleave`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "onmouseleave"))]
    pub fn onmouseleave(&self) -> JsValue {
        match self.absent {}
    }
}
