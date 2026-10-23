// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlBodyElement {
    /// `HTMLBodyElement.onlanguagechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onlanguagechange"))]
    pub fn onlanguagechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onlanguagechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onlanguagechange"))]
    pub fn set_onlanguagechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onmessage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.onmessageerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmessageerror"))]
    pub fn onmessageerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onmessageerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmessageerror"))]
    pub fn set_onmessageerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.onoffline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onoffline"))]
    pub fn onoffline(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onoffline`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onoffline"))]
    pub fn set_onoffline(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.ononline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ononline"))]
    pub fn ononline(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.ononline`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ononline"))]
    pub fn set_ononline(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlBodyElement {
    /// `HTMLBodyElement.onpagehide`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpagehide"))]
    pub fn onpagehide(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onpagehide`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpagehide"))]
    pub fn set_onpagehide(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.onpagereveal`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Window.pagereveal_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onpagereveal"))]
    pub fn onpagereveal(&self, feature: crate::features::HtmlBodyElementOnpagereveal) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLBodyElement.onpagereveal`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Window.pagereveal_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onpagereveal"))]
    pub fn set_onpagereveal(
        &self,
        feature: crate::features::HtmlBodyElementOnpagereveal,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLBodyElement.onpageshow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpageshow"))]
    pub fn onpageshow(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onpageshow`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpageshow"))]
    pub fn set_onpageshow(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.onpageswap`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.pageswap_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onpageswap"))]
    pub fn onpageswap(&self, feature: crate::features::HtmlBodyElementOnpageswap) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLBodyElement.onpageswap`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.pageswap_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onpageswap"))]
    pub fn set_onpageswap(
        &self,
        feature: crate::features::HtmlBodyElementOnpageswap,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLBodyElement.onpopstate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpopstate"))]
    pub fn onpopstate(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onpopstate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpopstate"))]
    pub fn set_onpopstate(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
