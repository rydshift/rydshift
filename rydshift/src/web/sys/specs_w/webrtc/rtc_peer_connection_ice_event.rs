// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `RTCPeerConnectionIceEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCPeerConnectionIceEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCPeerConnectionIceEvent"))]
pub struct RtcPeerConnectionIceEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for RtcPeerConnectionIceEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for RtcPeerConnectionIceEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcPeerConnectionIceEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcPeerConnectionIceEvent {}

impl Handle for RtcPeerConnectionIceEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcPeerConnectionIceEvent {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "RTCPeerConnectionIceEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcPeerConnectionIceEvent {
    /// `new RTCPeerConnectionIceEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "RTCPeerConnectionIceEvent", throws)
    )]
    pub fn new(scope: &Window, type_: &str) -> Result<RtcPeerConnectionIceEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new RTCPeerConnectionIceEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "RTCPeerConnectionIceEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &RtcPeerConnectionIceEventInit,
    ) -> Result<RtcPeerConnectionIceEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `RTCPeerConnectionIceEvent.candidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "candidate"))]
    pub fn candidate(&self) -> Option<RtcIceCandidate> {
        match self.absent {}
    }

    /// `RTCPeerConnectionIceEvent.url`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceEvent.url`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "url"))]
    pub fn url(
        &self,
        feature: crate::web::sys::features::RtcPeerConnectionIceEventUrl,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }
}

/// `RTCPeerConnectionIceErrorEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCPeerConnectionIceErrorEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "RTCPeerConnectionIceErrorEvent")
)]
pub struct RtcPeerConnectionIceErrorEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for RtcPeerConnectionIceErrorEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for RtcPeerConnectionIceErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcPeerConnectionIceErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcPeerConnectionIceErrorEvent {}

impl Handle for RtcPeerConnectionIceErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcPeerConnectionIceErrorEvent {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "RTCPeerConnectionIceErrorEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
