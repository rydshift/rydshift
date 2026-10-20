// What `presentation-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PresentationAvailability`: [MDN](https://developer.mozilla.org/docs/Web/API/PresentationAvailability).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationAvailability`).
#[cfg_attr(rydshift, rydshift::host(interface = "PresentationAvailability"))]
pub struct PresentationAvailability {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for PresentationAvailability {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for PresentationAvailability {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PresentationAvailability {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PresentationAvailability {}

impl Handle for PresentationAvailability {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PresentationAvailability {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PresentationAvailability"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PresentationAvailability {
    /// `PresentationAvailability.value`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationAvailability.value`).
    #[cfg_attr(rydshift, rydshift::host(getter = "value"))]
    pub fn value(&self) -> bool {
        match self.absent {}
    }

    /// `PresentationAvailability.onchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationAvailability.change_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onchange"))]
    pub fn onchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `PresentationAvailability.onchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationAvailability.change_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onchange"))]
    pub fn set_onchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `PresentationConnectionAvailableEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PresentationConnectionAvailableEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionAvailableEvent`).
#[cfg_attr(
    rydshift,
    rydshift::host(interface = "PresentationConnectionAvailableEvent")
)]
pub struct PresentationConnectionAvailableEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for PresentationConnectionAvailableEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for PresentationConnectionAvailableEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PresentationConnectionAvailableEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PresentationConnectionAvailableEvent {}

impl Handle for PresentationConnectionAvailableEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PresentationConnectionAvailableEvent {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "PresentationConnectionAvailableEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PresentationConnectionAvailableEvent {
    /// `new PresentationConnectionAvailableEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionAvailableEvent.PresentationConnectionAvailableEvent`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "PresentationConnectionAvailableEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::features::PresentationConnectionAvailableEvent,
        type_: &str,
        event_init_dict: &PresentationConnectionAvailableEventInit,
    ) -> Result<PresentationConnectionAvailableEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `PresentationConnectionAvailableEvent.connection`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionAvailableEvent.connection`).
    #[cfg_attr(rydshift, rydshift::host(getter = "connection"))]
    pub fn connection(&self) -> PresentationConnection {
        match self.absent {}
    }
}

/// `PresentationConnection`: [MDN](https://developer.mozilla.org/docs/Web/API/PresentationConnection).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection`).
#[cfg_attr(rydshift, rydshift::host(interface = "PresentationConnection"))]
pub struct PresentationConnection {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for PresentationConnection {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for PresentationConnection {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PresentationConnection {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PresentationConnection {}

impl Handle for PresentationConnection {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PresentationConnection {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PresentationConnection"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
