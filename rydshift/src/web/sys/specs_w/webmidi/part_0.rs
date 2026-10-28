// What `webmidi` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.requestMIDIAccess`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Navigator.requestMIDIAccess`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestMIDIAccess", throws, promise)
    )]
    pub fn request_midi_access(
        &self,
        feature: crate::web::sys::features::NavigatorRequestMidiAccess,
    ) -> Promised<Result<MidiAccess, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Navigator.requestMIDIAccess`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Navigator.requestMIDIAccess`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestMIDIAccess", throws, promise)
    )]
    pub fn request_midi_access_with_options(
        &self,
        feature: crate::web::sys::features::NavigatorRequestMidiAccess,
        options: &MidiOptions,
    ) -> Promised<Result<MidiAccess, JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }
}

/// `MIDIInputMap`: [MDN](https://developer.mozilla.org/docs/Web/API/MIDIInputMap).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MIDIInputMap"))]
pub struct MidiInputMap {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for MidiInputMap {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MidiInputMap {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MidiInputMap {}

impl Handle for MidiInputMap {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MidiInputMap {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MIDIInputMap"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MidiInputMap {
    /// `MIDIInputMap.size`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `MIDIInputMap.get`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap.get`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get"))]
    pub fn get(&self, key: &str) -> Option<MidiInput> {
        let _ = key;
        match self.absent {}
    }

    /// `MIDIInputMap.has`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap.has`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has"))]
    pub fn has(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `MIDIInputMap.entries`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap.entries`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "entries"))]
    pub fn entries(&self) -> Vec<(String, MidiInput)> {
        match self.absent {}
    }

    /// `MIDIInputMap.keys`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap.keys`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys"))]
    pub fn keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `MIDIInputMap.values`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<MidiInput> {
        match self.absent {}
    }
}

/// `MIDIOutputMap`: [MDN](https://developer.mozilla.org/docs/Web/API/MIDIOutputMap).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutputMap`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MIDIOutputMap"))]
pub struct MidiOutputMap {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for MidiOutputMap {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MidiOutputMap {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MidiOutputMap {}

impl Handle for MidiOutputMap {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MidiOutputMap {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MIDIOutputMap"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
