// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgsvgElement {
    /// `SVGSVGElement.onpagereveal`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Window.pagereveal_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onpagereveal"))]
    pub fn onpagereveal(&self, feature: crate::features::SvgsvgElementOnpagereveal) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGSVGElement.onpagereveal`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Window.pagereveal_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onpagereveal"))]
    pub fn set_onpagereveal(
        &self,
        feature: crate::features::SvgsvgElementOnpagereveal,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGSVGElement.onpageshow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpageshow"))]
    pub fn onpageshow(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.onpageshow`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpageshow"))]
    pub fn set_onpageshow(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGSVGElement.onpageswap`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.pageswap_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onpageswap"))]
    pub fn onpageswap(&self, feature: crate::features::SvgsvgElementOnpageswap) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGSVGElement.onpageswap`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.pageswap_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onpageswap"))]
    pub fn set_onpageswap(
        &self,
        feature: crate::features::SvgsvgElementOnpageswap,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGSVGElement.onpopstate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpopstate"))]
    pub fn onpopstate(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.onpopstate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpopstate"))]
    pub fn set_onpopstate(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGSVGElement.onrejectionhandled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onrejectionhandled"))]
    pub fn onrejectionhandled(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.onrejectionhandled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onrejectionhandled"))]
    pub fn set_onrejectionhandled(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl SvgsvgElement {
    /// `SVGSVGElement.onstorage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onstorage"))]
    pub fn onstorage(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.onstorage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onstorage"))]
    pub fn set_onstorage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGSVGElement.onunhandledrejection`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onunhandledrejection"))]
    pub fn onunhandledrejection(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.onunhandledrejection`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onunhandledrejection"))]
    pub fn set_onunhandledrejection(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGSVGElement.onunload`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onunload"))]
    pub fn onunload(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGSVGElement.onunload`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onunload"))]
    pub fn set_onunload(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
