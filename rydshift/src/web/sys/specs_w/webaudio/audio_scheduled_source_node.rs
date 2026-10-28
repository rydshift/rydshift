// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `AudioScheduledSourceNode`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioScheduledSourceNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioScheduledSourceNode"))]
pub struct AudioScheduledSourceNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for AudioScheduledSourceNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for AudioScheduledSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioScheduledSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioScheduledSourceNode {}

impl Handle for AudioScheduledSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioScheduledSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioScheduledSourceNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AudioScheduledSourceNode {
    /// `AudioScheduledSourceNode.onended`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onended"))]
    pub fn onended(&self) -> JsValue {
        match self.absent {}
    }

    /// `AudioScheduledSourceNode.onended`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onended"))]
    pub fn set_onended(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `AudioScheduledSourceNode.start`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start", throws))]
    pub fn start(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `AudioScheduledSourceNode.start`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start", throws))]
    pub fn start_with_when(&self, when: f64) -> Result<(), JsError> {
        let _ = when;
        match self.absent {}
    }

    /// `AudioScheduledSourceNode.stop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stop", throws))]
    pub fn stop(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `AudioScheduledSourceNode.stop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stop", throws))]
    pub fn stop_with_when(&self, when: f64) -> Result<(), JsError> {
        let _ = when;
        match self.absent {}
    }
}

/// `AnalyserNode`: [MDN](https://developer.mozilla.org/docs/Web/API/AnalyserNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AnalyserNode"))]
pub struct AnalyserNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for AnalyserNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for AnalyserNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AnalyserNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AnalyserNode {}

impl Handle for AnalyserNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AnalyserNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AnalyserNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
