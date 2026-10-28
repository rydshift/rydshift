// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.onkeydown`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onkeydown"))]
    pub fn set_onkeydown(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onkeypress`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onkeypress"))]
    pub fn onkeypress(&self, feature: crate::web::sys::features::DocumentOnkeypress) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onkeypress`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onkeypress"))]
    pub fn set_onkeypress(
        &self,
        feature: crate::web::sys::features::DocumentOnkeypress,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.onkeyup`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onkeyup"))]
    pub fn onkeyup(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onkeyup`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onkeyup"))]
    pub fn set_onkeyup(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onmousedown`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmousedown"))]
    pub fn onmousedown(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onmousedown`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmousedown"))]
    pub fn set_onmousedown(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onmouseenter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseenter"))]
    pub fn onmouseenter(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onmouseenter`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseenter"))]
    pub fn set_onmouseenter(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onmouseleave`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseleave"))]
    pub fn onmouseleave(&self) -> JsValue {
        match self.absent {}
    }
}

impl Document {
    /// `Document.onmouseleave`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseleave"))]
    pub fn set_onmouseleave(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onmousemove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmousemove"))]
    pub fn onmousemove(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onmousemove`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmousemove"))]
    pub fn set_onmousemove(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onmouseout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseout"))]
    pub fn onmouseout(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onmouseout`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseout"))]
    pub fn set_onmouseout(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onmouseover`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseover"))]
    pub fn onmouseover(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onmouseover`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseover"))]
    pub fn set_onmouseover(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onmouseup`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseup"))]
    pub fn onmouseup(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onmouseup`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseup"))]
    pub fn set_onmouseup(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onpaste`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpaste"))]
    pub fn onpaste(&self) -> JsValue {
        match self.absent {}
    }
}
