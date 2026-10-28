// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `RTCDTMFToneChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCDTMFToneChangeEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCDTMFToneChangeEvent"))]
pub struct RtcdtmfToneChangeEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for RtcdtmfToneChangeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for RtcdtmfToneChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcdtmfToneChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcdtmfToneChangeEvent {}

impl Handle for RtcdtmfToneChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcdtmfToneChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RTCDTMFToneChangeEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcdtmfToneChangeEvent {
    /// `new RTCDTMFToneChangeEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "RTCDTMFToneChangeEvent", throws)
    )]
    pub fn new(scope: &Window, type_: &str) -> Result<RtcdtmfToneChangeEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new RTCDTMFToneChangeEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "RTCDTMFToneChangeEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &RtcdtmfToneChangeEventInit,
    ) -> Result<RtcdtmfToneChangeEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `RTCDTMFToneChangeEvent.tone`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "tone"))]
    pub fn tone(&self) -> String {
        match self.absent {}
    }
}

/// `RTCStatsReport`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCStatsReport).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCStatsReport"))]
pub struct RtcStatsReport {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for RtcStatsReport {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcStatsReport {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcStatsReport {}

impl Handle for RtcStatsReport {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcStatsReport {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RTCStatsReport"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcStatsReport {
    /// `RTCStatsReport.size`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `RTCStatsReport.get`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get"))]
    pub fn get(&self, key: &str) -> JsValue {
        let _ = key;
        match self.absent {}
    }

    /// `RTCStatsReport.has`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has"))]
    pub fn has(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `RTCStatsReport.entries`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "entries"))]
    pub fn entries(&self) -> Vec<(String, JsValue)> {
        match self.absent {}
    }

    /// `RTCStatsReport.keys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys"))]
    pub fn keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `RTCStatsReport.values`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<JsValue> {
        match self.absent {}
    }
}

/// `RTCError`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCError).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCError`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCError"))]
pub struct RtcError {
    pub(in crate::web::sys) parent: DomException,
}

impl std::ops::Deref for RtcError {
    type Target = DomException;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &DomException {
        &self.parent
    }
}

impl Clone for RtcError {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcError {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcError {}

impl Handle for RtcError {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcError {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RTCError"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
