// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlBodyElement {
    /// `HTMLBodyElement.text`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.text`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "text"))]
    pub fn text(&self) -> String {
        match self.absent {}
    }

    /// `HTMLBodyElement.text`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.text`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "text"))]
    pub fn set_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.link`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.link`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "link"))]
    pub fn link(&self) -> String {
        match self.absent {}
    }

    /// `HTMLBodyElement.link`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.link`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "link"))]
    pub fn set_link(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.vLink`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.vLink`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "vLink"))]
    pub fn v_link(&self) -> String {
        match self.absent {}
    }

    /// `HTMLBodyElement.vLink`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.vLink`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "vLink"))]
    pub fn set_v_link(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.aLink`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.aLink`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "aLink"))]
    pub fn a_link(&self) -> String {
        match self.absent {}
    }

    /// `HTMLBodyElement.aLink`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.aLink`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "aLink"))]
    pub fn set_a_link(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.bgColor`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.bgColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "bgColor"))]
    pub fn bg_color(&self) -> String {
        match self.absent {}
    }

    /// `HTMLBodyElement.bgColor`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.bgColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "bgColor"))]
    pub fn set_bg_color(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlBodyElement {
    /// `HTMLBodyElement.background`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.background`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "background"))]
    pub fn background(&self) -> String {
        match self.absent {}
    }

    /// `HTMLBodyElement.background`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.background`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "background"))]
    pub fn set_background(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.onafterprint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onafterprint"))]
    pub fn onafterprint(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onafterprint`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onafterprint"))]
    pub fn set_onafterprint(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.onbeforeprint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onbeforeprint"))]
    pub fn onbeforeprint(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onbeforeprint`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onbeforeprint"))]
    pub fn set_onbeforeprint(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBodyElement.onbeforeunload`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.beforeunload_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onbeforeunload"))]
    pub fn onbeforeunload(
        &self,
        feature: crate::web::sys::features::HtmlBodyElementOnbeforeunload,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLBodyElement.onbeforeunload`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.beforeunload_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onbeforeunload"))]
    pub fn set_onbeforeunload(
        &self,
        feature: crate::web::sys::features::HtmlBodyElementOnbeforeunload,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLBodyElement.onhashchange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onhashchange"))]
    pub fn onhashchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLBodyElement.onhashchange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onhashchange"))]
    pub fn set_onhashchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
