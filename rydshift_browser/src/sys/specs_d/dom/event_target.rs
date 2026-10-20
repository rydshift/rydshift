// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EventTarget`: [MDN](https://developer.mozilla.org/docs/Web/API/EventTarget).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "EventTarget"))]
pub struct EventTarget {
    pub(in crate::sys) absent: Absent,
}

impl Clone for EventTarget {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for EventTarget {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for EventTarget {}

impl Handle for EventTarget {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for EventTarget {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "EventTarget"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl EventTarget {
    /// `new EventTarget(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "EventTarget", throws))]
    pub fn new(scope: &Global) -> Result<EventTarget, JsError> {
        match scope.absent {}
    }

    /// `EventTarget.addEventListener`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "addEventListener"))]
    pub fn add_event_listener(&self, type_: &str, callback: Option<&JsFunction>) {
        let _ = (type_, callback);
        match self.absent {}
    }

    /// `EventTarget.addEventListener`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "addEventListener"))]
    pub fn add_event_listener_with_options(
        &self,
        type_: &str,
        callback: Option<&JsFunction>,
        options: AddEventListenerOptionsOrBoolean,
    ) {
        let _ = (type_, callback, options);
        match self.absent {}
    }

    /// `EventTarget.removeEventListener`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "removeEventListener"))]
    pub fn remove_event_listener(&self, type_: &str, callback: Option<&JsFunction>) {
        let _ = (type_, callback);
        match self.absent {}
    }

    /// `EventTarget.removeEventListener`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "removeEventListener"))]
    pub fn remove_event_listener_with_options(
        &self,
        type_: &str,
        callback: Option<&JsFunction>,
        options: EventListenerOptionsOrBoolean,
    ) {
        let _ = (type_, callback, options);
        match self.absent {}
    }

    /// `EventTarget.dispatchEvent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "dispatchEvent", throws))]
    pub fn dispatch_event(&self, event: &Event) -> Result<bool, InvalidStateError> {
        let _ = event;
        match self.absent {}
    }
}

/// `AbortController`: [MDN](https://developer.mozilla.org/docs/Web/API/AbortController).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "AbortController"))]
pub struct AbortController {
    pub(in crate::sys) absent: Absent,
}

impl Clone for AbortController {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AbortController {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AbortController {}

impl Handle for AbortController {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AbortController {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "AbortController"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AbortController {
    /// `new AbortController(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "AbortController"))]
    pub fn new(scope: &Global) -> AbortController {
        match scope.absent {}
    }

    /// `AbortController.signal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "signal"))]
    pub fn signal(&self) -> AbortSignal {
        match self.absent {}
    }

    /// `AbortController.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "abort"))]
    pub fn abort(&self) {
        match self.absent {}
    }

    /// `AbortController.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "abort"))]
    pub fn abort_with_reason(&self, reason: &JsValue) {
        let _ = reason;
        match self.absent {}
    }
}

/// `AbortSignal`: [MDN](https://developer.mozilla.org/docs/Web/API/AbortSignal).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "AbortSignal"))]
pub struct AbortSignal {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for AbortSignal {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for AbortSignal {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AbortSignal {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AbortSignal {}

impl Handle for AbortSignal {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AbortSignal {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "AbortSignal"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
