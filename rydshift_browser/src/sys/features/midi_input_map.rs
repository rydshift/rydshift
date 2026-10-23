// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `MIDIInputMap`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MidiInputMap {
    _detected: (),
}

impl MidiInputMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIInputMap"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIOutputMap`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutputMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MidiOutputMap {
    _detected: (),
}

impl MidiOutputMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIOutputMap"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIAccess`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIAccess`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MidiAccess {
    _detected: (),
}

impl MidiAccess {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIAccess"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIAccess.onstatechange`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MIDIAccess.statechange_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MidiAccessOnstatechange {
    _detected: (),
}

impl MidiAccessOnstatechange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MIDIAccess.onstatechange"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIPort`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIPort`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MidiPort {
    _detected: (),
}

impl MidiPort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIPort"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIInput`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInput`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MidiInput {
    _detected: (),
}

impl MidiInput {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIInput"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIOutput`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutput`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MidiOutput {
    _detected: (),
}

impl MidiOutput {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIOutput"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIOutput.clear`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.MIDIOutput.clear`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MidiOutputClear {
    _detected: (),
}

impl MidiOutputClear {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MIDIOutput.clear"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIMessageEvent`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIMessageEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MidiMessageEvent {
    _detected: (),
}

impl MidiMessageEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIMessageEvent"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIConnectionEvent`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIConnectionEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MidiConnectionEvent {
    _detected: (),
}

impl MidiConnectionEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MIDIConnectionEvent"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCPeerConnection.onicecandidateerror`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnection.icecandidateerror_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcPeerConnectionOnicecandidateerror {
    _detected: (),
}

impl RtcPeerConnectionOnicecandidateerror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCPeerConnection.onicecandidateerror")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCPeerConnection.setIdentityProvider`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.RTCPeerConnection.setIdentityProvider`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcPeerConnectionSetIdentityProvider {
    _detected: (),
}

impl RtcPeerConnectionSetIdentityProvider {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCPeerConnection.setIdentityProvider")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
