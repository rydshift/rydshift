// What `generic-sensor` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Sensor`: [MDN](https://developer.mozilla.org/docs/Web/API/Sensor).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Sensor"))]
pub struct Sensor {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for Sensor {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Sensor {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Sensor {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Sensor {}

impl Handle for Sensor {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Sensor {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Sensor"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Sensor {
    /// `Sensor.activated`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor.activated`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "activated"))]
    pub fn activated(&self) -> bool {
        match self.absent {}
    }

    /// `Sensor.hasReading`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor.hasReading`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hasReading"))]
    pub fn has_reading(&self) -> bool {
        match self.absent {}
    }

    /// `Sensor.timestamp`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor.timestamp`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "timestamp"))]
    pub fn timestamp(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `Sensor.start`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor.start`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start"))]
    pub fn start(&self) {
        match self.absent {}
    }

    /// `Sensor.stop`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor.stop`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stop"))]
    pub fn stop(&self) {
        match self.absent {}
    }

    /// `Sensor.onreading`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor.reading_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onreading"))]
    pub fn onreading(&self) -> JsValue {
        match self.absent {}
    }

    /// `Sensor.onreading`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor.reading_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onreading"))]
    pub fn set_onreading(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Sensor.onactivate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor.activate_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onactivate"))]
    pub fn onactivate(&self) -> JsValue {
        match self.absent {}
    }

    /// `Sensor.onactivate`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor.activate_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onactivate"))]
    pub fn set_onactivate(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Sensor.onerror`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }
}

impl Sensor {
    /// `Sensor.onerror`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `SensorErrorEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/SensorErrorEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.SensorErrorEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SensorErrorEvent"))]
pub struct SensorErrorEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for SensorErrorEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for SensorErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SensorErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SensorErrorEvent {}

impl Handle for SensorErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SensorErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SensorErrorEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SensorErrorEvent {
    /// `new SensorErrorEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SensorErrorEvent.SensorErrorEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "SensorErrorEvent"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::SensorErrorEvent,
        type_: &str,
        error_event_init_dict: &SensorErrorEventInit,
    ) -> SensorErrorEvent {
        let _ = (feature, type_, error_event_init_dict);
        match scope.absent {}
    }

    /// `SensorErrorEvent.error`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SensorErrorEvent.error`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "error"))]
    pub fn error(&self) -> DomException {
        match self.absent {}
    }
}
