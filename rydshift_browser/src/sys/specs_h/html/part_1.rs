// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgElement {
    /// `SVGElement.onfocus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onfocus"))]
    pub fn onfocus(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onfocus`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onfocus"))]
    pub fn set_onfocus(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.oninput`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "oninput"))]
    pub fn oninput(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.oninput`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "oninput"))]
    pub fn set_oninput(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onkeydown`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onkeydown"))]
    pub fn onkeydown(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onkeydown`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onkeydown"))]
    pub fn set_onkeydown(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onkeypress`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onkeypress"))]
    pub fn onkeypress(&self, feature: crate::features::SvgElementOnkeypress) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.onkeypress`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onkeypress"))]
    pub fn set_onkeypress(
        &self,
        feature: crate::features::SvgElementOnkeypress,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGElement.onkeyup`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onkeyup"))]
    pub fn onkeyup(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onkeyup`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onkeyup"))]
    pub fn set_onkeyup(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl SvgElement {
    /// `SVGElement.onload`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onload"))]
    pub fn onload(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onload`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onload"))]
    pub fn set_onload(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onmousedown`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmousedown"))]
    pub fn onmousedown(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onmousedown`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmousedown"))]
    pub fn set_onmousedown(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onmouseenter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmouseenter"))]
    pub fn onmouseenter(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onmouseenter`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmouseenter"))]
    pub fn set_onmouseenter(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onmouseleave`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmouseleave"))]
    pub fn onmouseleave(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onmouseleave`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmouseleave"))]
    pub fn set_onmouseleave(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onmousemove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmousemove"))]
    pub fn onmousemove(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onmousemove`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmousemove"))]
    pub fn set_onmousemove(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
