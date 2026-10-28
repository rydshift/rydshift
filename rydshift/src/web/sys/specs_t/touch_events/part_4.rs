// What `touch-events` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MathMlElement {
    /// `MathMLElement.ontouchstart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchstart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ontouchstart"))]
    pub fn ontouchstart(
        &self,
        feature: crate::web::sys::features::MathMlElementOntouchstart,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.ontouchstart`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchstart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ontouchstart"))]
    pub fn set_ontouchstart(
        &self,
        feature: crate::web::sys::features::MathMlElementOntouchstart,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MathMLElement.ontouchend`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ontouchend"))]
    pub fn ontouchend(
        &self,
        feature: crate::web::sys::features::MathMlElementOntouchend,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.ontouchend`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ontouchend"))]
    pub fn set_ontouchend(
        &self,
        feature: crate::web::sys::features::MathMlElementOntouchend,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MathMLElement.ontouchmove`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchmove_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ontouchmove"))]
    pub fn ontouchmove(
        &self,
        feature: crate::web::sys::features::MathMlElementOntouchmove,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.ontouchmove`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchmove_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ontouchmove"))]
    pub fn set_ontouchmove(
        &self,
        feature: crate::web::sys::features::MathMlElementOntouchmove,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MathMLElement.ontouchcancel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchcancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ontouchcancel"))]
    pub fn ontouchcancel(
        &self,
        feature: crate::web::sys::features::MathMlElementOntouchcancel,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.ontouchcancel`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchcancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ontouchcancel"))]
    pub fn set_ontouchcancel(
        &self,
        feature: crate::web::sys::features::MathMlElementOntouchcancel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `Touch`: [MDN](https://developer.mozilla.org/docs/Web/API/Touch).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Touch"))]
pub struct Touch {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Touch {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Touch {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Touch {}

impl Handle for Touch {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Touch {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Touch"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
