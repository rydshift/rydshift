// What `webmidi` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MidiOutput {
    /// `MIDIOutput.send`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutput.send`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "send", throws))]
    pub fn send(&self, data: &[u8]) -> Result<(), JsError> {
        let _ = data;
        match self.absent {}
    }

    /// `MIDIOutput.send`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutput.send`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "send", throws))]
    pub fn send_with_timestamp(&self, data: &[u8], timestamp: f64) -> Result<(), JsError> {
        let _ = (data, timestamp);
        match self.absent {}
    }

    /// `MIDIOutput.clear`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.MIDIOutput.clear`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear"))]
    pub fn clear(&self, feature: crate::web::sys::features::MidiOutputClear) {
        let _ = feature;
        match self.absent {}
    }
}

/// `MIDIMessageEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/MIDIMessageEvent).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIMessageEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MIDIMessageEvent"))]
pub struct MidiMessageEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for MidiMessageEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for MidiMessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MidiMessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MidiMessageEvent {}

impl Handle for MidiMessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MidiMessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MIDIMessageEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MidiMessageEvent {
    /// `new MIDIMessageEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIMessageEvent.MIDIMessageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MIDIMessageEvent", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::MidiMessageEvent,
        type_: &str,
    ) -> Result<MidiMessageEvent, JsError> {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new MIDIMessageEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIMessageEvent.MIDIMessageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MIDIMessageEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Global,
        feature: crate::web::sys::features::MidiMessageEvent,
        type_: &str,
        event_init_dict: &MidiMessageEventInit,
    ) -> Result<MidiMessageEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `MIDIMessageEvent.data`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIMessageEvent.data`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "data", throws))]
    pub fn data(&self) -> Result<Option<Vec<u8>>, JsError> {
        match self.absent {}
    }
}

/// `MIDIConnectionEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/MIDIConnectionEvent).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIConnectionEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MIDIConnectionEvent"))]
pub struct MidiConnectionEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for MidiConnectionEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for MidiConnectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MidiConnectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MidiConnectionEvent {}

impl Handle for MidiConnectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MidiConnectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MIDIConnectionEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
