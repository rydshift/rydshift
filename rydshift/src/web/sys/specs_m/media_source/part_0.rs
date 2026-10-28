// What `media-source` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl AudioTrack {
    /// `AudioTrack.sourceBuffer`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrack.sourceBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sourceBuffer"))]
    pub fn source_buffer(
        &self,
        feature: crate::web::sys::features::AudioTrackSourceBuffer,
    ) -> Option<SourceBuffer> {
        let _ = feature;
        match self.absent {}
    }
}

impl VideoTrack {
    /// `VideoTrack.sourceBuffer`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrack.sourceBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sourceBuffer"))]
    pub fn source_buffer(
        &self,
        feature: crate::web::sys::features::VideoTrackSourceBuffer,
    ) -> Option<EventTarget> {
        let _ = feature;
        match self.absent {}
    }
}

impl TextTrack {
    /// `TextTrack.sourceBuffer`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.TextTrack.sourceBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sourceBuffer"))]
    pub fn source_buffer(
        &self,
        feature: crate::web::sys::features::TextTrackSourceBuffer,
    ) -> Option<SourceBuffer> {
        let _ = feature;
        match self.absent {}
    }
}

/// `MediaSource`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaSource).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaSource"))]
pub struct MediaSource {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for MediaSource {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for MediaSource {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaSource {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaSource {}

impl Handle for MediaSource {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaSource {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaSource"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
