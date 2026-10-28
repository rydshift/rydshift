// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlElement {
    /// `HTMLElement.oninput`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oninput"))]
    pub fn oninput(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.oninput`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oninput"))]
    pub fn set_oninput(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onkeydown`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onkeydown"))]
    pub fn onkeydown(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onkeydown`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onkeydown"))]
    pub fn set_onkeydown(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onkeypress`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onkeypress"))]
    pub fn onkeypress(&self, feature: crate::web::sys::features::HtmlElementOnkeypress) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.onkeypress`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onkeypress"))]
    pub fn set_onkeypress(
        &self,
        feature: crate::web::sys::features::HtmlElementOnkeypress,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLElement.onkeyup`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onkeyup"))]
    pub fn onkeyup(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onkeyup`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onkeyup"))]
    pub fn set_onkeyup(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onload`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onload"))]
    pub fn onload(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onload`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onload"))]
    pub fn set_onload(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlElement {
    /// `HTMLElement.onmousedown`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmousedown"))]
    pub fn onmousedown(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onmousedown`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmousedown"))]
    pub fn set_onmousedown(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onmouseenter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseenter"))]
    pub fn onmouseenter(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onmouseenter`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseenter"))]
    pub fn set_onmouseenter(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onmouseleave`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseleave"))]
    pub fn onmouseleave(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onmouseleave`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseleave"))]
    pub fn set_onmouseleave(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onmousemove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmousemove"))]
    pub fn onmousemove(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onmousemove`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmousemove"))]
    pub fn set_onmousemove(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onmouseout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseout"))]
    pub fn onmouseout(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onmouseout`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseout"))]
    pub fn set_onmouseout(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
