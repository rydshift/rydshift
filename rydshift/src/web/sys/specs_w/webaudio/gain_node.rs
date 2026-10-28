// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `GainNode`: [MDN](https://developer.mozilla.org/docs/Web/API/GainNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GainNode"))]
pub struct GainNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for GainNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for GainNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GainNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GainNode {}

impl Handle for GainNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GainNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GainNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GainNode {
    /// `new GainNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "GainNode", throws))]
    pub fn new(scope: &Window, context: &BaseAudioContext) -> Result<GainNode, JsError> {
        let _ = context;
        match scope.absent {}
    }

    /// `new GainNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "GainNode", throws))]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &GainOptions,
    ) -> Result<GainNode, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `GainNode.gain`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "gain"))]
    pub fn gain(&self) -> AudioParam {
        match self.absent {}
    }
}

/// `IIRFilterNode`: [MDN](https://developer.mozilla.org/docs/Web/API/IIRFilterNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IIRFilterNode"))]
pub struct IirFilterNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for IirFilterNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for IirFilterNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IirFilterNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IirFilterNode {}

impl Handle for IirFilterNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IirFilterNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IIRFilterNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IirFilterNode {
    /// `new IIRFilterNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "IIRFilterNode", throws))]
    pub fn new(
        scope: &Window,
        context: &BaseAudioContext,
        options: &IirFilterOptions,
    ) -> Result<IirFilterNode, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `IIRFilterNode.getFrequencyResponse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getFrequencyResponse"))]
    pub fn get_frequency_response(
        &self,
        frequency_hz: &JsValue,
        mag_response: &JsValue,
        phase_response: &JsValue,
    ) {
        let _ = (frequency_hz, mag_response, phase_response);
        match self.absent {}
    }
}

/// `MediaElementAudioSourceNode`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaElementAudioSourceNode).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "MediaElementAudioSourceNode")
)]
pub struct MediaElementAudioSourceNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for MediaElementAudioSourceNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for MediaElementAudioSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaElementAudioSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaElementAudioSourceNode {}

impl Handle for MediaElementAudioSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaElementAudioSourceNode {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "MediaElementAudioSourceNode")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
