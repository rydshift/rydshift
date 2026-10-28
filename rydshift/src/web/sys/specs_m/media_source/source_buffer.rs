// What `media-source` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SourceBuffer`: [MDN](https://developer.mozilla.org/docs/Web/API/SourceBuffer).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SourceBuffer"))]
pub struct SourceBuffer {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for SourceBuffer {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for SourceBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SourceBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SourceBuffer {}

impl Handle for SourceBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SourceBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SourceBuffer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SourceBuffer {
    /// `SourceBuffer.mode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.mode`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "mode"))]
    pub fn mode(&self, feature: crate::web::sys::features::SourceBufferMode) -> AppendMode {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.mode`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.mode`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "mode", throws))]
    pub fn set_mode(
        &self,
        feature: crate::web::sys::features::SourceBufferMode,
        value: AppendMode,
    ) -> Result<(), SourceBufferSetModeError> {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SourceBuffer.updating`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.updating`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "updating"))]
    pub fn updating(&self, feature: crate::web::sys::features::SourceBufferUpdating) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.buffered`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.buffered`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "buffered", throws))]
    pub fn buffered(
        &self,
        feature: crate::web::sys::features::SourceBufferBuffered,
    ) -> Result<TimeRanges, InvalidStateError> {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.timestampOffset`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.timestampOffset`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "timestampOffset"))]
    pub fn timestamp_offset(
        &self,
        feature: crate::web::sys::features::SourceBufferTimestampOffset,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.timestampOffset`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.timestampOffset`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "timestampOffset", throws))]
    pub fn set_timestamp_offset(
        &self,
        feature: crate::web::sys::features::SourceBufferTimestampOffset,
        value: f64,
    ) -> Result<(), SourceBufferSetTimestampOffsetError> {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SourceBuffer.audioTracks`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.SourceBuffer.audioTracks`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "audioTracks"))]
    pub fn audio_tracks(
        &self,
        feature: crate::web::sys::features::SourceBufferAudioTracks,
    ) -> AudioTrackList {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.videoTracks`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.SourceBuffer.videoTracks`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "videoTracks"))]
    pub fn video_tracks(
        &self,
        feature: crate::web::sys::features::SourceBufferVideoTracks,
    ) -> VideoTrackList {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.textTracks`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.SourceBuffer.textTracks`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "textTracks"))]
    pub fn text_tracks(
        &self,
        feature: crate::web::sys::features::SourceBufferTextTracks,
    ) -> TextTrackList {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.appendWindowStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.appendWindowStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "appendWindowStart"))]
    pub fn append_window_start(
        &self,
        feature: crate::web::sys::features::SourceBufferAppendWindowStart,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }
}
