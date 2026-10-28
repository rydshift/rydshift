// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlFrameSetElement {
    /// `HTMLFrameSetElement.onhashchange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onhashchange"))]
    pub fn onhashchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onhashchange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onhashchange"))]
    pub fn set_onhashchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onlanguagechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onlanguagechange"))]
    pub fn onlanguagechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onlanguagechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onlanguagechange"))]
    pub fn set_onlanguagechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onmessage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onmessageerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessageerror"))]
    pub fn onmessageerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onmessageerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessageerror"))]
    pub fn set_onmessageerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onoffline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onoffline"))]
    pub fn onoffline(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onoffline`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onoffline"))]
    pub fn set_onoffline(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlFrameSetElement {
    /// `HTMLFrameSetElement.ononline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ononline"))]
    pub fn ononline(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.ononline`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ononline"))]
    pub fn set_ononline(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onpagehide`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpagehide"))]
    pub fn onpagehide(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onpagehide`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpagehide"))]
    pub fn set_onpagehide(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onpagereveal`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Window.pagereveal_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpagereveal"))]
    pub fn onpagereveal(
        &self,
        feature: crate::web::sys::features::HtmlFrameSetElementOnpagereveal,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onpagereveal`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Window.pagereveal_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpagereveal"))]
    pub fn set_onpagereveal(
        &self,
        feature: crate::web::sys::features::HtmlFrameSetElementOnpagereveal,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onpageshow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpageshow"))]
    pub fn onpageshow(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onpageshow`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpageshow"))]
    pub fn set_onpageshow(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onpageswap`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.pageswap_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpageswap"))]
    pub fn onpageswap(
        &self,
        feature: crate::web::sys::features::HtmlFrameSetElementOnpageswap,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.onpageswap`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.pageswap_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpageswap"))]
    pub fn set_onpageswap(
        &self,
        feature: crate::web::sys::features::HtmlFrameSetElementOnpageswap,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
