// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `RTCStatsReport`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCStatsReport).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "RTCStatsReport"))]
pub struct RtcStatsReport {
    pub(in crate::sys) absent: Absent,
}

impl Clone for RtcStatsReport {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcStatsReport {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcStatsReport {}

impl Handle for RtcStatsReport {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcStatsReport {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCStatsReport"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcStatsReport {
    /// `RTCStatsReport.size`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `RTCStatsReport.get`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "get"))]
    pub fn get(&self, key: &str) -> JsValue {
        let _ = key;
        match self.absent {}
    }

    /// `RTCStatsReport.has`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "has"))]
    pub fn has(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `RTCStatsReport.entries`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "entries"))]
    pub fn entries(&self) -> Vec<(String, JsValue)> {
        match self.absent {}
    }

    /// `RTCStatsReport.keys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "keys"))]
    pub fn keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `RTCStatsReport.values`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "values"))]
    pub fn values(&self) -> Vec<JsValue> {
        match self.absent {}
    }
}

/// `RTCError`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCError).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCError`).
#[cfg_attr(rydshift, rydshift::host(interface = "RTCError"))]
pub struct RtcError {
    pub(in crate::sys) parent: DomException,
}

impl std::ops::Deref for RtcError {
    type Target = DomException;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &DomException {
        &self.parent
    }
}

impl Clone for RtcError {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcError {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcError {}

impl Handle for RtcError {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcError {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCError"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
