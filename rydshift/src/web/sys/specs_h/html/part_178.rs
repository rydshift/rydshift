// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MathMlElement {
    /// `MathMLElement.oninput`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oninput"))]
    pub fn oninput(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.oninput`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oninput"))]
    pub fn set_oninput(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.onkeydown`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onkeydown"))]
    pub fn onkeydown(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onkeydown`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onkeydown"))]
    pub fn set_onkeydown(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.onkeypress`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onkeypress"))]
    pub fn onkeypress(
        &self,
        feature: crate::web::sys::features::MathMlElementOnkeypress,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.onkeypress`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onkeypress"))]
    pub fn set_onkeypress(
        &self,
        feature: crate::web::sys::features::MathMlElementOnkeypress,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MathMLElement.onkeyup`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onkeyup"))]
    pub fn onkeyup(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onkeyup`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onkeyup"))]
    pub fn set_onkeyup(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.onmousedown`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmousedown"))]
    pub fn onmousedown(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onmousedown`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmousedown"))]
    pub fn set_onmousedown(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl MathMlElement {
    /// `MathMLElement.onmouseenter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseenter"))]
    pub fn onmouseenter(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onmouseenter`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseenter"))]
    pub fn set_onmouseenter(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.onmouseleave`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseleave"))]
    pub fn onmouseleave(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onmouseleave`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseleave"))]
    pub fn set_onmouseleave(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.onmousemove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmousemove"))]
    pub fn onmousemove(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onmousemove`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmousemove"))]
    pub fn set_onmousemove(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.onmouseout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseout"))]
    pub fn onmouseout(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onmouseout`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseout"))]
    pub fn set_onmouseout(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.onmouseover`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmouseover"))]
    pub fn onmouseover(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onmouseover`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmouseover"))]
    pub fn set_onmouseover(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
