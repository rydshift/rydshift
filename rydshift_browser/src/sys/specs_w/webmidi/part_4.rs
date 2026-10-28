// What `webmidi` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MidiConnectionEvent {
    /// `new MIDIConnectionEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIConnectionEvent.MIDIConnectionEvent`).
    #[cfg_attr(rydshift, rydshift::web(constructor = "MIDIConnectionEvent", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::features::MidiConnectionEvent,
        type_: &str,
    ) -> Result<MidiConnectionEvent, JsError> {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new MIDIConnectionEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIConnectionEvent.MIDIConnectionEvent`).
    #[cfg_attr(rydshift, rydshift::web(constructor = "MIDIConnectionEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Global,
        feature: crate::features::MidiConnectionEvent,
        type_: &str,
        event_init_dict: &MidiConnectionEventInit,
    ) -> Result<MidiConnectionEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `MIDIConnectionEvent.port`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIConnectionEvent.port`).
    #[cfg_attr(rydshift, rydshift::web(getter = "port"))]
    pub fn port(&self) -> Option<MidiPort> {
        match self.absent {}
    }
}

/// The dictionary `MIDIOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct MidiOptions {
    #[cfg_attr(rydshift, rydshift::web(member = "sysex"))]
    pub sysex: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "software"))]
    pub software: Option<bool>,
}

/// The enumeration `MIDIPortType`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MidiPortType {
    #[cfg_attr(rydshift, rydshift::web(value = "input"))]
    Input,
    #[cfg_attr(rydshift, rydshift::web(value = "output"))]
    Output,
}

/// The enumeration `MIDIPortDeviceState`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MidiPortDeviceState {
    #[cfg_attr(rydshift, rydshift::web(value = "disconnected"))]
    Disconnected,
    #[cfg_attr(rydshift, rydshift::web(value = "connected"))]
    Connected,
}

/// The enumeration `MIDIPortConnectionState`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MidiPortConnectionState {
    #[cfg_attr(rydshift, rydshift::web(value = "open"))]
    Open,
    #[cfg_attr(rydshift, rydshift::web(value = "closed"))]
    Closed,
    #[cfg_attr(rydshift, rydshift::web(value = "pending"))]
    Pending,
}

/// The dictionary `MIDIMessageEventInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct MidiMessageEventInit {
    #[cfg_attr(rydshift, rydshift::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "data"))]
    pub data: Option<Vec<u8>>,
}

/// The dictionary `MIDIConnectionEventInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct MidiConnectionEventInit {
    #[cfg_attr(rydshift, rydshift::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "port"))]
    pub port: Option<MidiPort>,
}
