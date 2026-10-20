// What `media-source` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `BufferedChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/BufferedChangeEvent).
/// Shipped by WebKit, not by every engine (browser-compat-data `api.BufferedChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(interface = "BufferedChangeEvent"))]
pub struct BufferedChangeEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for BufferedChangeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for BufferedChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BufferedChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BufferedChangeEvent {}

impl Handle for BufferedChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BufferedChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "BufferedChangeEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BufferedChangeEvent {
    /// `new BufferedChangeEvent(..)`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.BufferedChangeEvent.BufferedChangeEvent`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "BufferedChangeEvent"))]
    pub fn new(
        scope: &Global,
        feature: crate::features::BufferedChangeEvent,
        type_: &str,
    ) -> BufferedChangeEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new BufferedChangeEvent(..)`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.BufferedChangeEvent.BufferedChangeEvent`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "BufferedChangeEvent"))]
    pub fn new_with_event_init_dict(
        scope: &Global,
        feature: crate::features::BufferedChangeEvent,
        type_: &str,
        event_init_dict: &BufferedChangeEventInit,
    ) -> BufferedChangeEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `BufferedChangeEvent.addedRanges`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.BufferedChangeEvent.addedRanges`).
    #[cfg_attr(rydshift, rydshift::host(getter = "addedRanges"))]
    pub fn added_ranges(&self) -> TimeRanges {
        match self.absent {}
    }

    /// `BufferedChangeEvent.removedRanges`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.BufferedChangeEvent.removedRanges`).
    #[cfg_attr(rydshift, rydshift::host(getter = "removedRanges"))]
    pub fn removed_ranges(&self) -> TimeRanges {
        match self.absent {}
    }
}

/// `ManagedSourceBuffer`: [MDN](https://developer.mozilla.org/docs/Web/API/ManagedSourceBuffer).
/// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedSourceBuffer`).
#[cfg_attr(rydshift, rydshift::host(interface = "ManagedSourceBuffer"))]
pub struct ManagedSourceBuffer {
    pub(in crate::sys) parent: SourceBuffer,
}

impl std::ops::Deref for ManagedSourceBuffer {
    type Target = SourceBuffer;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SourceBuffer {
        &self.parent
    }
}

impl Clone for ManagedSourceBuffer {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ManagedSourceBuffer {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ManagedSourceBuffer {}

impl Handle for ManagedSourceBuffer {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ManagedSourceBuffer {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ManagedSourceBuffer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ManagedSourceBuffer {
    /// `ManagedSourceBuffer.onbufferedchange`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedSourceBuffer.bufferedchange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onbufferedchange"))]
    pub fn onbufferedchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `ManagedSourceBuffer.onbufferedchange`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedSourceBuffer.bufferedchange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onbufferedchange"))]
    pub fn set_onbufferedchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl AudioTrack {
    /// `AudioTrack.sourceBuffer`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrack.sourceBuffer`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sourceBuffer"))]
    pub fn source_buffer(
        &self,
        feature: crate::features::AudioTrackSourceBuffer,
    ) -> Option<SourceBuffer> {
        let _ = feature;
        match self.absent {}
    }
}

impl VideoTrack {
    /// `VideoTrack.sourceBuffer`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrack.sourceBuffer`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sourceBuffer"))]
    pub fn source_buffer(
        &self,
        feature: crate::features::VideoTrackSourceBuffer,
    ) -> Option<EventTarget> {
        let _ = feature;
        match self.absent {}
    }
}

impl TextTrack {
    /// `TextTrack.sourceBuffer`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.TextTrack.sourceBuffer`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sourceBuffer"))]
    pub fn source_buffer(
        &self,
        feature: crate::features::TextTrackSourceBuffer,
    ) -> Option<SourceBuffer> {
        let _ = feature;
        match self.absent {}
    }
}
