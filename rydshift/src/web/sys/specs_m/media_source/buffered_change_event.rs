// What `media-source` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `BufferedChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/BufferedChangeEvent).
/// Shipped by WebKit, not by every engine (browser-compat-data `api.BufferedChangeEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "BufferedChangeEvent"))]
pub struct BufferedChangeEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for BufferedChangeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for BufferedChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BufferedChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BufferedChangeEvent {}

impl Handle for BufferedChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BufferedChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "BufferedChangeEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BufferedChangeEvent {
    /// `new BufferedChangeEvent(..)`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.BufferedChangeEvent.BufferedChangeEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "BufferedChangeEvent"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::BufferedChangeEvent,
        type_: &str,
    ) -> BufferedChangeEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new BufferedChangeEvent(..)`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.BufferedChangeEvent.BufferedChangeEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "BufferedChangeEvent"))]
    pub fn new_with_event_init_dict(
        scope: &Global,
        feature: crate::web::sys::features::BufferedChangeEvent,
        type_: &str,
        event_init_dict: &BufferedChangeEventInit,
    ) -> BufferedChangeEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `BufferedChangeEvent.addedRanges`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.BufferedChangeEvent.addedRanges`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "addedRanges"))]
    pub fn added_ranges(&self) -> TimeRanges {
        match self.absent {}
    }

    /// `BufferedChangeEvent.removedRanges`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.BufferedChangeEvent.removedRanges`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "removedRanges"))]
    pub fn removed_ranges(&self) -> TimeRanges {
        match self.absent {}
    }
}

/// `ManagedSourceBuffer`: [MDN](https://developer.mozilla.org/docs/Web/API/ManagedSourceBuffer).
/// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedSourceBuffer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ManagedSourceBuffer"))]
pub struct ManagedSourceBuffer {
    pub(in crate::web::sys) parent: SourceBuffer,
}

impl std::ops::Deref for ManagedSourceBuffer {
    type Target = SourceBuffer;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SourceBuffer {
        &self.parent
    }
}

impl Clone for ManagedSourceBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ManagedSourceBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ManagedSourceBuffer {}

impl Handle for ManagedSourceBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ManagedSourceBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ManagedSourceBuffer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ManagedSourceBuffer {
    /// `ManagedSourceBuffer.onbufferedchange`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedSourceBuffer.bufferedchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onbufferedchange"))]
    pub fn onbufferedchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `ManagedSourceBuffer.onbufferedchange`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedSourceBuffer.bufferedchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onbufferedchange"))]
    pub fn set_onbufferedchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// The enumeration `ReadyState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ReadyState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "closed"))]
    Closed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "open"))]
    Open,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "ended"))]
    Ended,
}

/// The enumeration `EndOfStreamError`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EndOfStreamError {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "network"))]
    Network,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "decode"))]
    Decode,
}

/// The enumeration `AppendMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AppendMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "segments"))]
    Segments,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sequence"))]
    Sequence,
}

/// The dictionary `BufferedChangeEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct BufferedChangeEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "addedRanges"))]
    pub added_ranges: Option<TimeRanges>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "removedRanges"))]
    pub removed_ranges: Option<TimeRanges>,
}
