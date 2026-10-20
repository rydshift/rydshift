// What `media-source` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SourceBuffer`: [MDN](https://developer.mozilla.org/docs/Web/API/SourceBuffer).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer`).
#[cfg_attr(rydshift, rydshift::host(interface = "SourceBuffer"))]
pub struct SourceBuffer {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for SourceBuffer {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for SourceBuffer {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SourceBuffer {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SourceBuffer {}

impl Handle for SourceBuffer {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SourceBuffer {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SourceBuffer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SourceBuffer {
    /// `SourceBuffer.mode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.mode`).
    #[cfg_attr(rydshift, rydshift::host(getter = "mode"))]
    pub fn mode(&self, feature: crate::features::SourceBufferMode) -> AppendMode {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.mode`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.mode`).
    #[cfg_attr(rydshift, rydshift::host(setter = "mode", throws))]
    pub fn set_mode(
        &self,
        feature: crate::features::SourceBufferMode,
        value: AppendMode,
    ) -> Result<(), SourceBufferSetModeError> {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SourceBuffer.updating`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.updating`).
    #[cfg_attr(rydshift, rydshift::host(getter = "updating"))]
    pub fn updating(&self, feature: crate::features::SourceBufferUpdating) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.buffered`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.buffered`).
    #[cfg_attr(rydshift, rydshift::host(getter = "buffered", throws))]
    pub fn buffered(
        &self,
        feature: crate::features::SourceBufferBuffered,
    ) -> Result<TimeRanges, InvalidStateError> {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.timestampOffset`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.timestampOffset`).
    #[cfg_attr(rydshift, rydshift::host(getter = "timestampOffset"))]
    pub fn timestamp_offset(&self, feature: crate::features::SourceBufferTimestampOffset) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.timestampOffset`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.timestampOffset`).
    #[cfg_attr(rydshift, rydshift::host(setter = "timestampOffset", throws))]
    pub fn set_timestamp_offset(
        &self,
        feature: crate::features::SourceBufferTimestampOffset,
        value: f64,
    ) -> Result<(), SourceBufferSetTimestampOffsetError> {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SourceBuffer.audioTracks`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.SourceBuffer.audioTracks`).
    #[cfg_attr(rydshift, rydshift::host(getter = "audioTracks"))]
    pub fn audio_tracks(
        &self,
        feature: crate::features::SourceBufferAudioTracks,
    ) -> AudioTrackList {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.videoTracks`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.SourceBuffer.videoTracks`).
    #[cfg_attr(rydshift, rydshift::host(getter = "videoTracks"))]
    pub fn video_tracks(
        &self,
        feature: crate::features::SourceBufferVideoTracks,
    ) -> VideoTrackList {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.textTracks`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.SourceBuffer.textTracks`).
    #[cfg_attr(rydshift, rydshift::host(getter = "textTracks"))]
    pub fn text_tracks(&self, feature: crate::features::SourceBufferTextTracks) -> TextTrackList {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.appendWindowStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.appendWindowStart`).
    #[cfg_attr(rydshift, rydshift::host(getter = "appendWindowStart"))]
    pub fn append_window_start(
        &self,
        feature: crate::features::SourceBufferAppendWindowStart,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }
}
