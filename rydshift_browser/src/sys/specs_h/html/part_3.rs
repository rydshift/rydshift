// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgElement {
    /// `SVGElement.autofocus`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "autofocus", throws))]
    pub fn set_autofocus(&self, value: bool) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.tabIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "tabIndex"))]
    pub fn tab_index(&self) -> i32 {
        match self.absent {}
    }

    /// `SVGElement.tabIndex`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "tabIndex"))]
    pub fn set_tab_index(&self, value: i32) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.focus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "focus"))]
    pub fn focus(&self) {
        match self.absent {}
    }

    /// `SVGElement.focus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "focus"))]
    pub fn focus_with_options(&self, options: &FocusOptions) {
        let _ = options;
        match self.absent {}
    }

    /// `SVGElement.blur`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "blur", throws))]
    pub fn blur(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}

impl SvgsvgElement {
    /// `SVGSVGElement.onafterprint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onafterprint"))]
    pub fn onafterprint(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.onafterprint`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onafterprint"))]
    pub fn set_onafterprint(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGSVGElement.onbeforeprint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforeprint"))]
    pub fn onbeforeprint(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.onbeforeprint`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforeprint"))]
    pub fn set_onbeforeprint(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGSVGElement.onbeforeunload`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.beforeunload_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforeunload"))]
    pub fn onbeforeunload(&self, feature: crate::features::SvgsvgElementOnbeforeunload) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGSVGElement.onbeforeunload`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.beforeunload_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforeunload"))]
    pub fn set_onbeforeunload(
        &self,
        feature: crate::features::SvgsvgElementOnbeforeunload,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGSVGElement.onhashchange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onhashchange"))]
    pub fn onhashchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.onhashchange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onhashchange"))]
    pub fn set_onhashchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGSVGElement.onlanguagechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onlanguagechange"))]
    pub fn onlanguagechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.onlanguagechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onlanguagechange"))]
    pub fn set_onlanguagechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl SvgsvgElement {
    /// `SVGSVGElement.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.onmessage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGSVGElement.onmessageerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmessageerror"))]
    pub fn onmessageerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.onmessageerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmessageerror"))]
    pub fn set_onmessageerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGSVGElement.onoffline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onoffline"))]
    pub fn onoffline(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.onoffline`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onoffline"))]
    pub fn set_onoffline(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGSVGElement.ononline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ononline"))]
    pub fn ononline(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.ononline`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ononline"))]
    pub fn set_ononline(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGSVGElement.onpagehide`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpagehide"))]
    pub fn onpagehide(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.onpagehide`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpagehide"))]
    pub fn set_onpagehide(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
