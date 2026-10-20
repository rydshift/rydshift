// What `touch-events` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgElement {
    /// `SVGElement.ontouchstart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchstart_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ontouchstart"))]
    pub fn ontouchstart(&self, feature: crate::features::SvgElementOntouchstart) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.ontouchstart`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchstart_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ontouchstart"))]
    pub fn set_ontouchstart(
        &self,
        feature: crate::features::SvgElementOntouchstart,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGElement.ontouchend`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchend_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ontouchend"))]
    pub fn ontouchend(&self, feature: crate::features::SvgElementOntouchend) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.ontouchend`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchend_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ontouchend"))]
    pub fn set_ontouchend(
        &self,
        feature: crate::features::SvgElementOntouchend,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGElement.ontouchmove`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchmove_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ontouchmove"))]
    pub fn ontouchmove(&self, feature: crate::features::SvgElementOntouchmove) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.ontouchmove`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchmove_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ontouchmove"))]
    pub fn set_ontouchmove(
        &self,
        feature: crate::features::SvgElementOntouchmove,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGElement.ontouchcancel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchcancel_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ontouchcancel"))]
    pub fn ontouchcancel(&self, feature: crate::features::SvgElementOntouchcancel) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.ontouchcancel`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchcancel_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ontouchcancel"))]
    pub fn set_ontouchcancel(
        &self,
        feature: crate::features::SvgElementOntouchcancel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
