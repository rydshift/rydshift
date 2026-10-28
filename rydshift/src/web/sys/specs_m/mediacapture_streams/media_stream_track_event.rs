// What `mediacapture-streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MediaStreamTrackEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaStreamTrackEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaStreamTrackEvent"))]
pub struct MediaStreamTrackEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for MediaStreamTrackEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for MediaStreamTrackEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaStreamTrackEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaStreamTrackEvent {}

impl Handle for MediaStreamTrackEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaStreamTrackEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaStreamTrackEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaStreamTrackEvent {
    /// `new MediaStreamTrackEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "MediaStreamTrackEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        type_: &str,
        event_init_dict: &MediaStreamTrackEventInit,
    ) -> Result<MediaStreamTrackEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `MediaStreamTrackEvent.track`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "track"))]
    pub fn track(&self) -> MediaStreamTrack {
        match self.absent {}
    }
}

/// `OverconstrainedError`: [MDN](https://developer.mozilla.org/docs/Web/API/OverconstrainedError).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OverconstrainedError`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "OverconstrainedError"))]
pub struct OverconstrainedError {
    pub(in crate::web::sys) parent: DomException,
}

impl std::ops::Deref for OverconstrainedError {
    type Target = DomException;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &DomException {
        &self.parent
    }
}

impl Clone for OverconstrainedError {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OverconstrainedError {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OverconstrainedError {}

impl Handle for OverconstrainedError {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for OverconstrainedError {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "OverconstrainedError"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl OverconstrainedError {
    /// `new OverconstrainedError(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OverconstrainedError.OverconstrainedError`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "OverconstrainedError"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::OverconstrainedError,
        constraint: &str,
    ) -> OverconstrainedError {
        let _ = (feature, constraint);
        match scope.absent {}
    }

    /// `new OverconstrainedError(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OverconstrainedError.OverconstrainedError`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "OverconstrainedError"))]
    pub fn new_with_message(
        scope: &Window,
        feature: crate::web::sys::features::OverconstrainedError,
        constraint: &str,
        message: &str,
    ) -> OverconstrainedError {
        let _ = (feature, constraint, message);
        match scope.absent {}
    }

    /// `OverconstrainedError.constraint`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OverconstrainedError.constraint`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "constraint"))]
    pub fn constraint(
        &self,
        feature: crate::web::sys::features::OverconstrainedErrorConstraint,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }
}

/// `MediaDevices`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaDevices).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaDevices"))]
pub struct MediaDevices {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for MediaDevices {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for MediaDevices {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaDevices {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaDevices {}

impl Handle for MediaDevices {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaDevices {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaDevices"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
