// What `webmidi` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MidiOutputMap {
    /// `MIDIOutputMap.size`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutputMap.size`).
    #[cfg_attr(rydshift, rydshift::host(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `MIDIOutputMap.get`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutputMap.get`).
    #[cfg_attr(rydshift, rydshift::host(method = "get"))]
    pub fn get(&self, key: &str) -> Option<MidiOutput> {
        let _ = key;
        match self.absent {}
    }

    /// `MIDIOutputMap.has`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutputMap.has`).
    #[cfg_attr(rydshift, rydshift::host(method = "has"))]
    pub fn has(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `MIDIOutputMap.entries`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutputMap.entries`).
    #[cfg_attr(rydshift, rydshift::host(method = "entries"))]
    pub fn entries(&self) -> Vec<(String, MidiOutput)> {
        match self.absent {}
    }

    /// `MIDIOutputMap.keys`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutputMap.keys`).
    #[cfg_attr(rydshift, rydshift::host(method = "keys"))]
    pub fn keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `MIDIOutputMap.values`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutputMap.values`).
    #[cfg_attr(rydshift, rydshift::host(method = "values"))]
    pub fn values(&self) -> Vec<MidiOutput> {
        match self.absent {}
    }
}

/// `MIDIAccess`: [MDN](https://developer.mozilla.org/docs/Web/API/MIDIAccess).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIAccess`).
#[cfg_attr(rydshift, rydshift::host(interface = "MIDIAccess"))]
pub struct MidiAccess {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for MidiAccess {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for MidiAccess {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MidiAccess {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MidiAccess {}

impl Handle for MidiAccess {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MidiAccess {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MIDIAccess"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MidiAccess {
    /// `MIDIAccess.inputs`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIAccess.inputs`).
    #[cfg_attr(rydshift, rydshift::host(getter = "inputs"))]
    pub fn inputs(&self) -> MidiInputMap {
        match self.absent {}
    }

    /// `MIDIAccess.outputs`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIAccess.outputs`).
    #[cfg_attr(rydshift, rydshift::host(getter = "outputs"))]
    pub fn outputs(&self) -> MidiOutputMap {
        match self.absent {}
    }

    /// `MIDIAccess.onstatechange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MIDIAccess.statechange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onstatechange"))]
    pub fn onstatechange(&self, feature: crate::features::MidiAccessOnstatechange) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MIDIAccess.onstatechange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MIDIAccess.statechange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onstatechange"))]
    pub fn set_onstatechange(
        &self,
        feature: crate::features::MidiAccessOnstatechange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MIDIAccess.sysexEnabled`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIAccess.sysexEnabled`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sysexEnabled"))]
    pub fn sysex_enabled(&self) -> bool {
        match self.absent {}
    }
}

/// `MIDIPort`: [MDN](https://developer.mozilla.org/docs/Web/API/MIDIPort).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIPort`).
#[cfg_attr(rydshift, rydshift::host(interface = "MIDIPort"))]
pub struct MidiPort {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for MidiPort {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for MidiPort {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MidiPort {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MidiPort {}

impl Handle for MidiPort {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MidiPort {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MIDIPort"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
