// What `presentation-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PresentationConnectionCloseEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PresentationConnectionCloseEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionCloseEvent`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "PresentationConnectionCloseEvent")
)]
pub struct PresentationConnectionCloseEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for PresentationConnectionCloseEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for PresentationConnectionCloseEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PresentationConnectionCloseEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PresentationConnectionCloseEvent {}

impl Handle for PresentationConnectionCloseEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PresentationConnectionCloseEvent {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "PresentationConnectionCloseEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PresentationConnectionCloseEvent {
    /// `new PresentationConnectionCloseEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionCloseEvent.PresentationConnectionCloseEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "PresentationConnectionCloseEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::PresentationConnectionCloseEvent,
        type_: &str,
        event_init_dict: &PresentationConnectionCloseEventInit,
    ) -> Result<PresentationConnectionCloseEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `PresentationConnectionCloseEvent.reason`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionCloseEvent.reason`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "reason"))]
    pub fn reason(&self) -> PresentationConnectionCloseReason {
        match self.absent {}
    }

    /// `PresentationConnectionCloseEvent.message`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionCloseEvent.message`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "message"))]
    pub fn message(&self) -> String {
        match self.absent {}
    }
}

/// `PresentationReceiver`: [MDN](https://developer.mozilla.org/docs/Web/API/PresentationReceiver).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationReceiver`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PresentationReceiver"))]
pub struct PresentationReceiver {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PresentationReceiver {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PresentationReceiver {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PresentationReceiver {}

impl Handle for PresentationReceiver {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PresentationReceiver {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PresentationReceiver"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PresentationReceiver {
    /// `PresentationReceiver.connectionList`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationReceiver.connectionList`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "connectionList", promise))]
    pub fn connection_list(&self) -> Promised<PresentationConnectionList> {
        match self.absent {}
    }
}

/// `PresentationConnectionList`: [MDN](https://developer.mozilla.org/docs/Web/API/PresentationConnectionList).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionList`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PresentationConnectionList"))]
pub struct PresentationConnectionList {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for PresentationConnectionList {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for PresentationConnectionList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PresentationConnectionList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PresentationConnectionList {}

impl Handle for PresentationConnectionList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PresentationConnectionList {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "PresentationConnectionList")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
