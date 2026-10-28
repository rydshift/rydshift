// What `webmidi` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MidiPort {
    /// `MIDIPort.id`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIPort.id`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `MIDIPort.manufacturer`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIPort.manufacturer`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "manufacturer"))]
    pub fn manufacturer(&self) -> Option<String> {
        match self.absent {}
    }

    /// `MIDIPort.name`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIPort.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `MIDIPort.type`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIPort.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> MidiPortType {
        match self.absent {}
    }

    /// `MIDIPort.version`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIPort.version`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "version"))]
    pub fn version(&self) -> Option<String> {
        match self.absent {}
    }

    /// `MIDIPort.state`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIPort.state`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "state"))]
    pub fn state(&self) -> MidiPortDeviceState {
        match self.absent {}
    }

    /// `MIDIPort.connection`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIPort.connection`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "connection"))]
    pub fn connection(&self) -> MidiPortConnectionState {
        match self.absent {}
    }

    /// `MIDIPort.onstatechange`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIPort.statechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onstatechange"))]
    pub fn onstatechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `MIDIPort.onstatechange`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIPort.statechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onstatechange"))]
    pub fn set_onstatechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MIDIPort.open`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIPort.open`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws, promise))]
    pub fn open(&self) -> Promised<Result<MidiPort, JsError>> {
        match self.absent {}
    }
}

impl MidiPort {
    /// `MIDIPort.close`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIPort.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", promise))]
    pub fn close(&self) -> Promised<MidiPort> {
        match self.absent {}
    }
}

/// `MIDIInput`: [MDN](https://developer.mozilla.org/docs/Web/API/MIDIInput).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInput`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MIDIInput"))]
pub struct MidiInput {
    pub(in crate::web::sys) parent: MidiPort,
}

impl std::ops::Deref for MidiInput {
    type Target = MidiPort;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &MidiPort {
        &self.parent
    }
}

impl Clone for MidiInput {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MidiInput {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MidiInput {}

impl Handle for MidiInput {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MidiInput {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MIDIInput"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MidiInput {
    /// `MIDIInput.onmidimessage`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInput.midimessage_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmidimessage"))]
    pub fn onmidimessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `MIDIInput.onmidimessage`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInput.midimessage_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmidimessage"))]
    pub fn set_onmidimessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `MIDIOutput`: [MDN](https://developer.mozilla.org/docs/Web/API/MIDIOutput).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIOutput`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MIDIOutput"))]
pub struct MidiOutput {
    pub(in crate::web::sys) parent: MidiPort,
}

impl std::ops::Deref for MidiOutput {
    type Target = MidiPort;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &MidiPort {
        &self.parent
    }
}

impl Clone for MidiOutput {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MidiOutput {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MidiOutput {}

impl Handle for MidiOutput {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MidiOutput {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MIDIOutput"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
