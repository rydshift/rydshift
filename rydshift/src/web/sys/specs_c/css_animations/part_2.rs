// What `css-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlElement {
    /// `HTMLElement.onanimationstart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationstart"))]
    pub fn onanimationstart(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onanimationstart`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationstart"))]
    pub fn set_onanimationstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onanimationiteration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationiteration"))]
    pub fn onanimationiteration(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onanimationiteration`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationiteration"))]
    pub fn set_onanimationiteration(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onanimationend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationend"))]
    pub fn onanimationend(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onanimationend`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationend"))]
    pub fn set_onanimationend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onanimationcancel`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.animationcancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationcancel"))]
    pub fn onanimationcancel(
        &self,
        feature: crate::web::sys::features::HtmlElementOnanimationcancel,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.onanimationcancel`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.animationcancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationcancel"))]
    pub fn set_onanimationcancel(
        &self,
        feature: crate::web::sys::features::HtmlElementOnanimationcancel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Window {
    /// `Window.onanimationstart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationstart"))]
    pub fn onanimationstart(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onanimationstart`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationstart"))]
    pub fn set_onanimationstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onanimationiteration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationiteration"))]
    pub fn onanimationiteration(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onanimationiteration`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationiteration"))]
    pub fn set_onanimationiteration(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onanimationend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationend"))]
    pub fn onanimationend(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onanimationend`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationend"))]
    pub fn set_onanimationend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onanimationcancel`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.animationcancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationcancel"))]
    pub fn onanimationcancel(
        &self,
        feature: crate::web::sys::features::WindowOnanimationcancel,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onanimationcancel`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.animationcancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationcancel"))]
    pub fn set_onanimationcancel(
        &self,
        feature: crate::web::sys::features::WindowOnanimationcancel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
