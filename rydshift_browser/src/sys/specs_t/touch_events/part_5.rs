// What `touch-events` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MathMlElement {
    /// `MathMLElement.ontouchstart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchstart_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ontouchstart"))]
    pub fn ontouchstart(&self, feature: crate::features::MathMlElementOntouchstart) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.ontouchstart`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchstart_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ontouchstart"))]
    pub fn set_ontouchstart(
        &self,
        feature: crate::features::MathMlElementOntouchstart,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MathMLElement.ontouchend`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchend_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ontouchend"))]
    pub fn ontouchend(&self, feature: crate::features::MathMlElementOntouchend) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.ontouchend`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchend_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ontouchend"))]
    pub fn set_ontouchend(
        &self,
        feature: crate::features::MathMlElementOntouchend,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MathMLElement.ontouchmove`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchmove_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ontouchmove"))]
    pub fn ontouchmove(&self, feature: crate::features::MathMlElementOntouchmove) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.ontouchmove`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchmove_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ontouchmove"))]
    pub fn set_ontouchmove(
        &self,
        feature: crate::features::MathMlElementOntouchmove,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MathMLElement.ontouchcancel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchcancel_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ontouchcancel"))]
    pub fn ontouchcancel(&self, feature: crate::features::MathMlElementOntouchcancel) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.ontouchcancel`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchcancel_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ontouchcancel"))]
    pub fn set_ontouchcancel(
        &self,
        feature: crate::features::MathMlElementOntouchcancel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
