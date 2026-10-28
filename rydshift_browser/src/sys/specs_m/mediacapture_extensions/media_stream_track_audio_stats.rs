// What `mediacapture-extensions` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MediaStreamTrackAudioStats`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaStreamTrackAudioStats).
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackAudioStats`).
#[cfg_attr(rydshift, rydshift::web(interface = "MediaStreamTrackAudioStats"))]
pub struct MediaStreamTrackAudioStats {
    pub(in crate::sys) absent: Absent,
}

impl Clone for MediaStreamTrackAudioStats {
    #[cfg_attr(rydshift, rydshift::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaStreamTrackAudioStats {
    #[cfg_attr(rydshift, rydshift::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaStreamTrackAudioStats {}

impl Handle for MediaStreamTrackAudioStats {
    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaStreamTrackAudioStats {
    #[cfg_attr(rydshift, rydshift::web(instance_of = "MediaStreamTrackAudioStats"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaStreamTrackAudioStats {
    /// `MediaStreamTrackAudioStats.latency`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackAudioStats.latency`).
    #[cfg_attr(rydshift, rydshift::web(getter = "latency"))]
    pub fn latency(&self) -> f64 {
        match self.absent {}
    }

    /// `MediaStreamTrackAudioStats.averageLatency`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackAudioStats.averageLatency`).
    #[cfg_attr(rydshift, rydshift::web(getter = "averageLatency"))]
    pub fn average_latency(&self) -> f64 {
        match self.absent {}
    }

    /// `MediaStreamTrackAudioStats.minimumLatency`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackAudioStats.minimumLatency`).
    #[cfg_attr(rydshift, rydshift::web(getter = "minimumLatency"))]
    pub fn minimum_latency(&self) -> f64 {
        match self.absent {}
    }

    /// `MediaStreamTrackAudioStats.maximumLatency`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackAudioStats.maximumLatency`).
    #[cfg_attr(rydshift, rydshift::web(getter = "maximumLatency"))]
    pub fn maximum_latency(&self) -> f64 {
        match self.absent {}
    }

    /// `MediaStreamTrackAudioStats.resetLatency`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackAudioStats.resetLatency`).
    #[cfg_attr(rydshift, rydshift::web(method = "resetLatency"))]
    pub fn reset_latency(&self) {
        match self.absent {}
    }

    /// `MediaStreamTrackAudioStats.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackAudioStats.toJSON`).
    #[cfg_attr(rydshift, rydshift::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `MediaStreamTrackVideoStats`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaStreamTrackVideoStats).
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackVideoStats`).
#[cfg_attr(rydshift, rydshift::web(interface = "MediaStreamTrackVideoStats"))]
pub struct MediaStreamTrackVideoStats {
    pub(in crate::sys) absent: Absent,
}

impl Clone for MediaStreamTrackVideoStats {
    #[cfg_attr(rydshift, rydshift::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaStreamTrackVideoStats {
    #[cfg_attr(rydshift, rydshift::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaStreamTrackVideoStats {}

impl Handle for MediaStreamTrackVideoStats {
    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaStreamTrackVideoStats {
    #[cfg_attr(rydshift, rydshift::web(instance_of = "MediaStreamTrackVideoStats"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaStreamTrackVideoStats {
    /// `MediaStreamTrackVideoStats.deliveredFrames`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackVideoStats.deliveredFrames`).
    #[cfg_attr(rydshift, rydshift::web(getter = "deliveredFrames"))]
    pub fn delivered_frames(&self) -> u64 {
        match self.absent {}
    }

    /// `MediaStreamTrackVideoStats.discardedFrames`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackVideoStats.discardedFrames`).
    #[cfg_attr(rydshift, rydshift::web(getter = "discardedFrames"))]
    pub fn discarded_frames(&self) -> u64 {
        match self.absent {}
    }

    /// `MediaStreamTrackVideoStats.totalFrames`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackVideoStats.totalFrames`).
    #[cfg_attr(rydshift, rydshift::web(getter = "totalFrames"))]
    pub fn total_frames(&self) -> u64 {
        match self.absent {}
    }

    /// `MediaStreamTrackVideoStats.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackVideoStats.toJSON`).
    #[cfg_attr(rydshift, rydshift::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}
