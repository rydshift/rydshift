// What `webxr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrSessionEvent {
    /// `new XRSessionEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSessionEvent.XRSessionEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XRSessionEvent", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::XrSessionEvent,
        type_: &str,
        event_init_dict: &XrSessionEventInit,
    ) -> Result<XrSessionEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `XRSessionEvent.session`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSessionEvent.session`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "session"))]
    pub fn session(&self) -> XrSession {
        match self.absent {}
    }
}

/// `XRInputSourceEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/XRInputSourceEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourceEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRInputSourceEvent"))]
pub struct XrInputSourceEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for XrInputSourceEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for XrInputSourceEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrInputSourceEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrInputSourceEvent {}

impl Handle for XrInputSourceEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrInputSourceEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRInputSourceEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrInputSourceEvent {
    /// `new XRInputSourceEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourceEvent.XRInputSourceEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "XRInputSourceEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::XrInputSourceEvent,
        type_: &str,
        event_init_dict: &XrInputSourceEventInit,
    ) -> Result<XrInputSourceEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `XRInputSourceEvent.frame`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourceEvent.frame`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "frame"))]
    pub fn frame(&self) -> XrFrame {
        match self.absent {}
    }

    /// `XRInputSourceEvent.inputSource`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourceEvent.inputSource`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "inputSource"))]
    pub fn input_source(&self) -> XrInputSource {
        match self.absent {}
    }
}

/// `XRInputSourcesChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/XRInputSourcesChangeEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourcesChangeEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRInputSourcesChangeEvent"))]
pub struct XrInputSourcesChangeEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for XrInputSourcesChangeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for XrInputSourcesChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrInputSourcesChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrInputSourcesChangeEvent {}

impl Handle for XrInputSourcesChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrInputSourcesChangeEvent {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "XRInputSourcesChangeEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrInputSourcesChangeEvent {
    /// `new XRInputSourcesChangeEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourcesChangeEvent.XRInputSourcesChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "XRInputSourcesChangeEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::XrInputSourcesChangeEvent,
        type_: &str,
        event_init_dict: &XrInputSourcesChangeEventInit,
    ) -> Result<XrInputSourcesChangeEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `XRInputSourcesChangeEvent.session`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourcesChangeEvent.session`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "session"))]
    pub fn session(&self) -> XrSession {
        match self.absent {}
    }

    /// `XRInputSourcesChangeEvent.added`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourcesChangeEvent.added`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "added"))]
    pub fn added(&self) -> Vec<XrInputSource> {
        match self.absent {}
    }

    /// `XRInputSourcesChangeEvent.removed`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourcesChangeEvent.removed`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "removed"))]
    pub fn removed(&self) -> Vec<XrInputSource> {
        match self.absent {}
    }
}
