// What `touch-events` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Touch`: [MDN](https://developer.mozilla.org/docs/Web/API/Touch).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch`).
#[cfg_attr(rydshift, rydshift::host(interface = "Touch"))]
pub struct Touch {
    pub(in crate::sys) absent: Absent,
}

impl Clone for Touch {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Touch {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Touch {}

impl Handle for Touch {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Touch {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Touch"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Touch {
    /// `new Touch(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.Touch`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "Touch", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::features::Touch,
        touch_init_dict: &TouchInit,
    ) -> Result<Touch, JsError> {
        let _ = (feature, touch_init_dict);
        match scope.absent {}
    }

    /// `Touch.identifier`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.identifier`).
    #[cfg_attr(rydshift, rydshift::host(getter = "identifier"))]
    pub fn identifier(&self, feature: crate::features::TouchIdentifier) -> i32 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.target`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.target`).
    #[cfg_attr(rydshift, rydshift::host(getter = "target"))]
    pub fn target(&self, feature: crate::features::TouchTarget) -> EventTarget {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.screenX`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.screenX`).
    #[cfg_attr(rydshift, rydshift::host(getter = "screenX"))]
    pub fn screen_x(&self, feature: crate::features::TouchScreenX) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.screenY`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.screenY`).
    #[cfg_attr(rydshift, rydshift::host(getter = "screenY"))]
    pub fn screen_y(&self, feature: crate::features::TouchScreenY) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.clientX`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.clientX`).
    #[cfg_attr(rydshift, rydshift::host(getter = "clientX"))]
    pub fn client_x(&self, feature: crate::features::TouchClientX) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.clientY`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.clientY`).
    #[cfg_attr(rydshift, rydshift::host(getter = "clientY"))]
    pub fn client_y(&self, feature: crate::features::TouchClientY) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.pageX`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.pageX`).
    #[cfg_attr(rydshift, rydshift::host(getter = "pageX"))]
    pub fn page_x(&self, feature: crate::features::TouchPageX) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.pageY`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.pageY`).
    #[cfg_attr(rydshift, rydshift::host(getter = "pageY"))]
    pub fn page_y(&self, feature: crate::features::TouchPageY) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.radiusX`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.radiusX`).
    #[cfg_attr(rydshift, rydshift::host(getter = "radiusX"))]
    pub fn radius_x(&self, feature: crate::features::TouchRadiusX) -> f32 {
        let _ = feature;
        match self.absent {}
    }
}
