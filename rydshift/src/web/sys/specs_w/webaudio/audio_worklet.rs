// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `AudioWorklet`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioWorklet).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioWorklet"))]
pub struct AudioWorklet {
    pub(in crate::web::sys) parent: Worklet,
}

impl std::ops::Deref for AudioWorklet {
    type Target = Worklet;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Worklet {
        &self.parent
    }
}

impl Clone for AudioWorklet {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioWorklet {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioWorklet {}

impl Handle for AudioWorklet {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioWorklet {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioWorklet"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AudioWorklet {
    /// `AudioWorklet.port`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.AudioWorklet.port`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "port"))]
    pub fn port(&self, feature: crate::web::sys::features::AudioWorkletPort) -> MessagePort {
        let _ = feature;
        match self.absent {}
    }
}

/// `AudioParamMap`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioParamMap).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioParamMap"))]
pub struct AudioParamMap {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for AudioParamMap {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioParamMap {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioParamMap {}

impl Handle for AudioParamMap {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioParamMap {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioParamMap"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AudioParamMap {
    /// `AudioParamMap.size`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `AudioParamMap.get`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get"))]
    pub fn get(&self, key: &str) -> Option<AudioParam> {
        let _ = key;
        match self.absent {}
    }

    /// `AudioParamMap.has`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has"))]
    pub fn has(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `AudioParamMap.entries`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "entries"))]
    pub fn entries(&self) -> Vec<(String, AudioParam)> {
        match self.absent {}
    }

    /// `AudioParamMap.keys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys"))]
    pub fn keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AudioParamMap.values`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<AudioParam> {
        match self.absent {}
    }
}

/// `AudioWorkletNode`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioWorkletNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioWorkletNode"))]
pub struct AudioWorkletNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for AudioWorkletNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for AudioWorkletNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioWorkletNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioWorkletNode {}

impl Handle for AudioWorkletNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioWorkletNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioWorkletNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
