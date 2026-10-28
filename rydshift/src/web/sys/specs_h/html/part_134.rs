// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.onresize`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onresize"))]
    pub fn set_onresize(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onscroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onscroll"))]
    pub fn onscroll(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onscroll`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onscroll"))]
    pub fn set_onscroll(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onscrollend`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.scrollend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onscrollend"))]
    pub fn onscrollend(&self, feature: crate::web::sys::features::WindowOnscrollend) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onscrollend`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.scrollend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onscrollend"))]
    pub fn set_onscrollend(
        &self,
        feature: crate::web::sys::features::WindowOnscrollend,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Window.onsecuritypolicyviolation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onsecuritypolicyviolation"))]
    pub fn onsecuritypolicyviolation(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onsecuritypolicyviolation`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onsecuritypolicyviolation"))]
    pub fn set_onsecuritypolicyviolation(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onwheel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onwheel"))]
    pub fn onwheel(&self, feature: crate::web::sys::features::WindowOnwheel) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onwheel`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onwheel"))]
    pub fn set_onwheel(
        &self,
        feature: crate::web::sys::features::WindowOnwheel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Window.onafterprint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onafterprint"))]
    pub fn onafterprint(&self) -> JsValue {
        match self.absent {}
    }
}

impl Window {
    /// `Window.onafterprint`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onafterprint"))]
    pub fn set_onafterprint(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onbeforeprint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onbeforeprint"))]
    pub fn onbeforeprint(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onbeforeprint`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onbeforeprint"))]
    pub fn set_onbeforeprint(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onbeforeunload`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.beforeunload_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onbeforeunload"))]
    pub fn onbeforeunload(
        &self,
        feature: crate::web::sys::features::WindowOnbeforeunload,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onbeforeunload`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.beforeunload_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onbeforeunload"))]
    pub fn set_onbeforeunload(
        &self,
        feature: crate::web::sys::features::WindowOnbeforeunload,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Window.onhashchange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onhashchange"))]
    pub fn onhashchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onhashchange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onhashchange"))]
    pub fn set_onhashchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onlanguagechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onlanguagechange"))]
    pub fn onlanguagechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onlanguagechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onlanguagechange"))]
    pub fn set_onlanguagechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }
}
