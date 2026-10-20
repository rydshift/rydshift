// What `webmidi` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MidiConnectionEvent {
    /// `new MIDIConnectionEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIConnectionEvent.MIDIConnectionEvent`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "MIDIConnectionEvent", throws))]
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
    #[cfg_attr(rydshift, rydshift::host(constructor = "MIDIConnectionEvent", throws))]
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
    #[cfg_attr(rydshift, rydshift::host(getter = "port"))]
    pub fn port(&self) -> Option<MidiPort> {
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.requestMIDIAccess`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Navigator.requestMIDIAccess`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "requestMIDIAccess", throws, promise)
    )]
    pub fn request_midi_access(
        &self,
        feature: crate::features::NavigatorRequestMidiAccess,
    ) -> Promised<Result<MidiAccess, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Navigator.requestMIDIAccess`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Navigator.requestMIDIAccess`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "requestMIDIAccess", throws, promise)
    )]
    pub fn request_midi_access_with_options(
        &self,
        feature: crate::features::NavigatorRequestMidiAccess,
        options: &MidiOptions,
    ) -> Promised<Result<MidiAccess, JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }
}

/// The enumeration `MIDIPortType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MidiPortType {
    #[cfg_attr(rydshift, rydshift::host(value = "input"))]
    Input,
    #[cfg_attr(rydshift, rydshift::host(value = "output"))]
    Output,
}

/// The enumeration `MIDIPortDeviceState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MidiPortDeviceState {
    #[cfg_attr(rydshift, rydshift::host(value = "disconnected"))]
    Disconnected,
    #[cfg_attr(rydshift, rydshift::host(value = "connected"))]
    Connected,
}

/// The enumeration `MIDIPortConnectionState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MidiPortConnectionState {
    #[cfg_attr(rydshift, rydshift::host(value = "open"))]
    Open,
    #[cfg_attr(rydshift, rydshift::host(value = "closed"))]
    Closed,
    #[cfg_attr(rydshift, rydshift::host(value = "pending"))]
    Pending,
}

/// The dictionary `MIDIMessageEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MidiMessageEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "data"))]
    pub data: Option<Vec<u8>>,
}

/// The dictionary `MIDIConnectionEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MidiConnectionEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "port"))]
    pub port: Option<MidiPort>,
}

/// The dictionary `MIDIOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MidiOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "sysex"))]
    pub sysex: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "software"))]
    pub software: Option<bool>,
}
