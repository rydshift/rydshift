// What `orientation-event` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `DeviceMotionEventAcceleration`: [MDN](https://developer.mozilla.org/docs/Web/API/DeviceMotionEventAcceleration).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventAcceleration`).
#[cfg_attr(rydshift, rydshift::host(interface = "DeviceMotionEventAcceleration"))]
pub struct DeviceMotionEventAcceleration {
    pub(in crate::sys) absent: Absent,
}

impl Clone for DeviceMotionEventAcceleration {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DeviceMotionEventAcceleration {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DeviceMotionEventAcceleration {}

impl Handle for DeviceMotionEventAcceleration {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DeviceMotionEventAcceleration {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "DeviceMotionEventAcceleration")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DeviceMotionEventAcceleration {
    /// `DeviceMotionEventAcceleration.x`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventAcceleration.x`).
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `DeviceMotionEventAcceleration.y`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventAcceleration.y`).
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `DeviceMotionEventAcceleration.z`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventAcceleration.z`).
    #[cfg_attr(rydshift, rydshift::host(getter = "z"))]
    pub fn z(&self) -> Option<f64> {
        match self.absent {}
    }
}

/// `DeviceMotionEventRotationRate`: [MDN](https://developer.mozilla.org/docs/Web/API/DeviceMotionEventRotationRate).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventRotationRate`).
#[cfg_attr(rydshift, rydshift::host(interface = "DeviceMotionEventRotationRate"))]
pub struct DeviceMotionEventRotationRate {
    pub(in crate::sys) absent: Absent,
}

impl Clone for DeviceMotionEventRotationRate {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DeviceMotionEventRotationRate {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DeviceMotionEventRotationRate {}

impl Handle for DeviceMotionEventRotationRate {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DeviceMotionEventRotationRate {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "DeviceMotionEventRotationRate")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DeviceMotionEventRotationRate {
    /// `DeviceMotionEventRotationRate.alpha`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventRotationRate.alpha`).
    #[cfg_attr(rydshift, rydshift::host(getter = "alpha"))]
    pub fn alpha(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `DeviceMotionEventRotationRate.beta`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventRotationRate.beta`).
    #[cfg_attr(rydshift, rydshift::host(getter = "beta"))]
    pub fn beta(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `DeviceMotionEventRotationRate.gamma`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventRotationRate.gamma`).
    #[cfg_attr(rydshift, rydshift::host(getter = "gamma"))]
    pub fn gamma(&self) -> Option<f64> {
        match self.absent {}
    }
}

/// `DeviceMotionEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/DeviceMotionEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "DeviceMotionEvent"))]
pub struct DeviceMotionEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for DeviceMotionEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for DeviceMotionEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DeviceMotionEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DeviceMotionEvent {}

impl Handle for DeviceMotionEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DeviceMotionEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "DeviceMotionEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
