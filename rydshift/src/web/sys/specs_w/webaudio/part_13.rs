// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl BiquadFilterNode {
    /// `new BiquadFilterNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "BiquadFilterNode", throws))]
    pub fn new(scope: &Window, context: &BaseAudioContext) -> Result<BiquadFilterNode, JsError> {
        let _ = context;
        match scope.absent {}
    }

    /// `new BiquadFilterNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "BiquadFilterNode", throws))]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &BiquadFilterOptions,
    ) -> Result<BiquadFilterNode, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `BiquadFilterNode.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> BiquadFilterType {
        match self.absent {}
    }

    /// `BiquadFilterNode.type`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "type"))]
    pub fn set_type_(&self, value: BiquadFilterType) {
        let _ = value;
        match self.absent {}
    }

    /// `BiquadFilterNode.frequency`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "frequency"))]
    pub fn frequency(&self) -> AudioParam {
        match self.absent {}
    }

    /// `BiquadFilterNode.detune`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "detune"))]
    pub fn detune(&self) -> AudioParam {
        match self.absent {}
    }

    /// `BiquadFilterNode.Q`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "Q"))]
    pub fn q(&self) -> AudioParam {
        match self.absent {}
    }

    /// `BiquadFilterNode.gain`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "gain"))]
    pub fn gain(&self) -> AudioParam {
        match self.absent {}
    }

    /// `BiquadFilterNode.getFrequencyResponse`.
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

/// `ChannelMergerNode`: [MDN](https://developer.mozilla.org/docs/Web/API/ChannelMergerNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ChannelMergerNode"))]
pub struct ChannelMergerNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for ChannelMergerNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for ChannelMergerNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ChannelMergerNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ChannelMergerNode {}

impl Handle for ChannelMergerNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ChannelMergerNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ChannelMergerNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ChannelMergerNode {
    /// `new ChannelMergerNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "ChannelMergerNode", throws)
    )]
    pub fn new(scope: &Window, context: &BaseAudioContext) -> Result<ChannelMergerNode, JsError> {
        let _ = context;
        match scope.absent {}
    }

    /// `new ChannelMergerNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "ChannelMergerNode", throws)
    )]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &ChannelMergerOptions,
    ) -> Result<ChannelMergerNode, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }
}

/// `ChannelSplitterNode`: [MDN](https://developer.mozilla.org/docs/Web/API/ChannelSplitterNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ChannelSplitterNode"))]
pub struct ChannelSplitterNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for ChannelSplitterNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for ChannelSplitterNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ChannelSplitterNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ChannelSplitterNode {}

impl Handle for ChannelSplitterNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ChannelSplitterNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ChannelSplitterNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
