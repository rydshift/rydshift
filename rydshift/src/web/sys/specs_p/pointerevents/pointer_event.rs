// What `pointerevents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PointerEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PointerEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PointerEvent"))]
pub struct PointerEvent {
    pub(in crate::web::sys) parent: MouseEvent,
}

impl std::ops::Deref for PointerEvent {
    type Target = MouseEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &MouseEvent {
        &self.parent
    }
}

impl Clone for PointerEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PointerEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PointerEvent {}

impl Handle for PointerEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PointerEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PointerEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PointerEvent {
    /// `new PointerEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PointerEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<PointerEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new PointerEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PointerEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &PointerEventInit,
    ) -> Result<PointerEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `PointerEvent.pointerId`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pointerId"))]
    pub fn pointer_id(&self) -> i32 {
        match self.absent {}
    }

    /// `PointerEvent.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> f64 {
        match self.absent {}
    }

    /// `PointerEvent.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> f64 {
        match self.absent {}
    }

    /// `PointerEvent.pressure`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pressure"))]
    pub fn pressure(&self) -> f32 {
        match self.absent {}
    }

    /// `PointerEvent.tangentialPressure`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "tangentialPressure"))]
    pub fn tangential_pressure(&self) -> f32 {
        match self.absent {}
    }

    /// `PointerEvent.tiltX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "tiltX"))]
    pub fn tilt_x(&self) -> i32 {
        match self.absent {}
    }

    /// `PointerEvent.tiltY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "tiltY"))]
    pub fn tilt_y(&self) -> i32 {
        match self.absent {}
    }

    /// `PointerEvent.twist`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "twist"))]
    pub fn twist(&self) -> i32 {
        match self.absent {}
    }
}

impl PointerEvent {
    /// `PointerEvent.altitudeAngle`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PointerEvent.altitudeAngle`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "altitudeAngle"))]
    pub fn altitude_angle(
        &self,
        feature: crate::web::sys::features::PointerEventAltitudeAngle,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `PointerEvent.azimuthAngle`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PointerEvent.azimuthAngle`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "azimuthAngle"))]
    pub fn azimuth_angle(
        &self,
        feature: crate::web::sys::features::PointerEventAzimuthAngle,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `PointerEvent.pointerType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pointerType"))]
    pub fn pointer_type(&self) -> String {
        match self.absent {}
    }

    /// `PointerEvent.isPrimary`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isPrimary"))]
    pub fn is_primary(&self) -> bool {
        match self.absent {}
    }

    /// `PointerEvent.persistentDeviceId`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PointerEvent.persistentDeviceId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "persistentDeviceId"))]
    pub fn persistent_device_id(
        &self,
        feature: crate::web::sys::features::PointerEventPersistentDeviceId,
    ) -> i32 {
        let _ = feature;
        match self.absent {}
    }

    /// `PointerEvent.getCoalescedEvents`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PointerEvent.getCoalescedEvents`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getCoalescedEvents"))]
    pub fn get_coalesced_events(
        &self,
        feature: crate::web::sys::features::PointerEventGetCoalescedEvents,
    ) -> Vec<PointerEvent> {
        let _ = feature;
        match self.absent {}
    }

    /// `PointerEvent.getPredictedEvents`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PointerEvent.getPredictedEvents`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getPredictedEvents"))]
    pub fn get_predicted_events(
        &self,
        feature: crate::web::sys::features::PointerEventGetPredictedEvents,
    ) -> Vec<PointerEvent> {
        let _ = feature;
        match self.absent {}
    }
}
