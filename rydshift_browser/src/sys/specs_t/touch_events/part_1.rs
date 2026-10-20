// What `touch-events` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Touch {
    /// `Touch.radiusY`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.radiusY`).
    #[cfg_attr(rydshift, rydshift::host(getter = "radiusY"))]
    pub fn radius_y(&self, feature: crate::features::TouchRadiusY) -> f32 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.rotationAngle`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.rotationAngle`).
    #[cfg_attr(rydshift, rydshift::host(getter = "rotationAngle"))]
    pub fn rotation_angle(&self, feature: crate::features::TouchRotationAngle) -> f32 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.force`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch.force`).
    #[cfg_attr(rydshift, rydshift::host(getter = "force"))]
    pub fn force(&self, feature: crate::features::TouchForce) -> f32 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.altitudeAngle`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.Touch.altitudeAngle`).
    #[cfg_attr(rydshift, rydshift::host(getter = "altitudeAngle"))]
    pub fn altitude_angle(&self, feature: crate::features::TouchAltitudeAngle) -> f32 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.azimuthAngle`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.Touch.azimuthAngle`).
    #[cfg_attr(rydshift, rydshift::host(getter = "azimuthAngle"))]
    pub fn azimuth_angle(&self, feature: crate::features::TouchAzimuthAngle) -> f32 {
        let _ = feature;
        match self.absent {}
    }

    /// `Touch.touchType`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.Touch.touchType`).
    #[cfg_attr(rydshift, rydshift::host(getter = "touchType"))]
    pub fn touch_type(&self, feature: crate::features::TouchTouchType) -> TouchType {
        let _ = feature;
        match self.absent {}
    }
}

/// `TouchList`: [MDN](https://developer.mozilla.org/docs/Web/API/TouchList).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchList`).
#[cfg_attr(rydshift, rydshift::host(interface = "TouchList"))]
pub struct TouchList {
    pub(in crate::sys) absent: Absent,
}

impl Clone for TouchList {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TouchList {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TouchList {}

impl Handle for TouchList {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TouchList {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TouchList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TouchList {
    /// `TouchList.length`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchList.length`).
    #[cfg_attr(rydshift, rydshift::host(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `TouchList.item`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchList.item`).
    #[cfg_attr(rydshift, rydshift::host(method = "item"))]
    pub fn item(&self, index: u32) -> JsValue {
        let _ = index;
        match self.absent {}
    }
}

/// `TouchEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/TouchEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TouchEvent`).
#[cfg_attr(rydshift, rydshift::host(interface = "TouchEvent"))]
pub struct TouchEvent {
    pub(in crate::sys) parent: UiEvent,
}

impl std::ops::Deref for TouchEvent {
    type Target = UiEvent;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &UiEvent {
        &self.parent
    }
}

impl Clone for TouchEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TouchEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TouchEvent {}

impl Handle for TouchEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TouchEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TouchEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
