// What `mediacapture-transform` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MediaStreamTrackProcessor`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaStreamTrackProcessor).
/// Shipped by WebKit, not by every engine (browser-compat-data `api.MediaStreamTrackProcessor`).
#[cfg_attr(rydshift, rydshift::host(interface = "MediaStreamTrackProcessor"))]
pub struct MediaStreamTrackProcessor {
    pub(in crate::sys) absent: Absent,
}

impl Clone for MediaStreamTrackProcessor {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaStreamTrackProcessor {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaStreamTrackProcessor {}

impl Handle for MediaStreamTrackProcessor {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaStreamTrackProcessor {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MediaStreamTrackProcessor"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaStreamTrackProcessor {
    /// `new MediaStreamTrackProcessor(..)`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.MediaStreamTrackProcessor.MediaStreamTrackProcessor`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "MediaStreamTrackProcessor", throws)
    )]
    pub fn new(
        scope: &WorkerGlobalScope,
        feature: crate::features::MediaStreamTrackProcessor,
        init: &MediaStreamTrackProcessorInit,
    ) -> Result<MediaStreamTrackProcessor, JsError> {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `MediaStreamTrackProcessor.readable`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.MediaStreamTrackProcessor.readable`).
    #[cfg_attr(rydshift, rydshift::host(getter = "readable", throws))]
    pub fn readable(&self) -> Result<ReadableStream, JsError> {
        match self.absent {}
    }
}

/// `VideoTrackGenerator`: [MDN](https://developer.mozilla.org/docs/Web/API/VideoTrackGenerator).
/// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackGenerator`).
#[cfg_attr(rydshift, rydshift::host(interface = "VideoTrackGenerator"))]
pub struct VideoTrackGenerator {
    pub(in crate::sys) absent: Absent,
}

impl Clone for VideoTrackGenerator {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VideoTrackGenerator {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VideoTrackGenerator {}

impl Handle for VideoTrackGenerator {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VideoTrackGenerator {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "VideoTrackGenerator"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl VideoTrackGenerator {
    /// `new VideoTrackGenerator(..)`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackGenerator.VideoTrackGenerator`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "VideoTrackGenerator"))]
    pub fn new(
        scope: &WorkerGlobalScope,
        feature: crate::features::VideoTrackGenerator,
    ) -> VideoTrackGenerator {
        let _ = feature;
        match scope.absent {}
    }

    /// `VideoTrackGenerator.writable`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackGenerator.writable`).
    #[cfg_attr(rydshift, rydshift::host(getter = "writable", throws))]
    pub fn writable(&self) -> Result<WritableStream, JsError> {
        match self.absent {}
    }

    /// `VideoTrackGenerator.muted`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackGenerator.muted`).
    #[cfg_attr(rydshift, rydshift::host(getter = "muted"))]
    pub fn muted(&self) -> bool {
        match self.absent {}
    }

    /// `VideoTrackGenerator.muted`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackGenerator.muted`).
    #[cfg_attr(rydshift, rydshift::host(setter = "muted"))]
    pub fn set_muted(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `VideoTrackGenerator.track`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackGenerator.track`).
    #[cfg_attr(rydshift, rydshift::host(getter = "track"))]
    pub fn track(&self) -> MediaStreamTrack {
        match self.absent {}
    }
}

/// The dictionary `MediaStreamTrackProcessorInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MediaStreamTrackProcessorInit {
    #[cfg_attr(rydshift, rydshift::host(member = "maxBufferSize"))]
    pub max_buffer_size: Option<u16>,
}
