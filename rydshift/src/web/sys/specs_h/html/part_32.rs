// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlBodyElement {
    /// `HTMLBodyElement.onlanguagechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onlanguagechange"))]
    pub fn onlanguagechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onlanguagechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onlanguagechange"))]
    pub fn set_onlanguagechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onmessage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.onmessageerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessageerror"))]
    pub fn onmessageerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onmessageerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessageerror"))]
    pub fn set_onmessageerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.onoffline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onoffline"))]
    pub fn onoffline(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onoffline`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onoffline"))]
    pub fn set_onoffline(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.ononline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ononline"))]
    pub fn ononline(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.ononline`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ononline"))]
    pub fn set_ononline(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlBodyElement {
    /// `HTMLBodyElement.onpagehide`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpagehide"))]
    pub fn onpagehide(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onpagehide`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpagehide"))]
    pub fn set_onpagehide(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.onpagereveal`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Window.pagereveal_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpagereveal"))]
    pub fn onpagereveal(
        &self,
        feature: crate::web::sys::features::HtmlBodyElementOnpagereveal,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLBodyElement.onpagereveal`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Window.pagereveal_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpagereveal"))]
    pub fn set_onpagereveal(
        &self,
        feature: crate::web::sys::features::HtmlBodyElementOnpagereveal,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLBodyElement.onpageshow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpageshow"))]
    pub fn onpageshow(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onpageshow`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpageshow"))]
    pub fn set_onpageshow(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.onpageswap`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.pageswap_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpageswap"))]
    pub fn onpageswap(
        &self,
        feature: crate::web::sys::features::HtmlBodyElementOnpageswap,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLBodyElement.onpageswap`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.pageswap_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpageswap"))]
    pub fn set_onpageswap(
        &self,
        feature: crate::web::sys::features::HtmlBodyElementOnpageswap,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLBodyElement.onpopstate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpopstate"))]
    pub fn onpopstate(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onpopstate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpopstate"))]
    pub fn set_onpopstate(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
