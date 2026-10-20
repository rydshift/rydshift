// What `webmidi` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MIDIInputMap`: [MDN](https://developer.mozilla.org/docs/Web/API/MIDIInputMap).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap`).
#[cfg_attr(rydshift, rydshift::host(interface = "MIDIInputMap"))]
pub struct MidiInputMap {
    pub(in crate::sys) absent: Absent,
}

impl Clone for MidiInputMap {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MidiInputMap {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MidiInputMap {}

impl Handle for MidiInputMap {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MidiInputMap {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MIDIInputMap"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MidiInputMap {
    /// `MIDIInputMap.size`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap.size`).
    #[cfg_attr(rydshift, rydshift::host(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `MIDIInputMap.get`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap.get`).
    #[cfg_attr(rydshift, rydshift::host(method = "get"))]
    pub fn get(&self, key: &str) -> Option<MidiInput> {
        let _ = key;
        match self.absent {}
    }

    /// `MIDIInputMap.has`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap.has`).
    #[cfg_attr(rydshift, rydshift::host(method = "has"))]
    pub fn has(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `MIDIInputMap.entries`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap.entries`).
    #[cfg_attr(rydshift, rydshift::host(method = "entries"))]
    pub fn entries(&self) -> Vec<(String, MidiInput)> {
        match self.absent {}
    }

    /// `MIDIInputMap.keys`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap.keys`).
    #[cfg_attr(rydshift, rydshift::host(method = "keys"))]
    pub fn keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `MIDIInputMap.values`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap.values`).
    #[cfg_attr(rydshift, rydshift::host(method = "values"))]
    pub fn values(&self) -> Vec<MidiInput> {
        match self.absent {}
    }
}

/// `MIDIOutputMap`: [MDN](https://developer.mozilla.org/docs/Web/API/MIDIOutputMap).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutputMap`).
#[cfg_attr(rydshift, rydshift::host(interface = "MIDIOutputMap"))]
pub struct MidiOutputMap {
    pub(in crate::sys) absent: Absent,
}

impl Clone for MidiOutputMap {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MidiOutputMap {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MidiOutputMap {}

impl Handle for MidiOutputMap {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MidiOutputMap {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MIDIOutputMap"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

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
