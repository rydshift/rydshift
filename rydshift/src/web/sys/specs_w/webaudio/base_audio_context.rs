// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `BaseAudioContext`: [MDN](https://developer.mozilla.org/docs/Web/API/BaseAudioContext).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "BaseAudioContext"))]
pub struct BaseAudioContext {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for BaseAudioContext {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for BaseAudioContext {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BaseAudioContext {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BaseAudioContext {}

impl Handle for BaseAudioContext {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BaseAudioContext {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "BaseAudioContext"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BaseAudioContext {
    /// `BaseAudioContext.destination`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "destination"))]
    pub fn destination(&self) -> AudioDestinationNode {
        match self.absent {}
    }

    /// `BaseAudioContext.sampleRate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sampleRate"))]
    pub fn sample_rate(&self) -> f32 {
        match self.absent {}
    }

    /// `BaseAudioContext.currentTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentTime"))]
    pub fn current_time(&self) -> f64 {
        match self.absent {}
    }

    /// `BaseAudioContext.listener`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "listener"))]
    pub fn listener(&self) -> AudioListener {
        match self.absent {}
    }

    /// `BaseAudioContext.state`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "state"))]
    pub fn state(&self) -> AudioContextState {
        match self.absent {}
    }

    /// `BaseAudioContext.renderQuantumSize`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BaseAudioContext.renderQuantumSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "renderQuantumSize"))]
    pub fn render_quantum_size(
        &self,
        feature: crate::web::sys::features::BaseAudioContextRenderQuantumSize,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `BaseAudioContext.audioWorklet`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "audioWorklet", throws))]
    pub fn audio_worklet(&self) -> Result<AudioWorklet, JsError> {
        match self.absent {}
    }

    /// `BaseAudioContext.onstatechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onstatechange"))]
    pub fn onstatechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `BaseAudioContext.onstatechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onstatechange"))]
    pub fn set_onstatechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `BaseAudioContext.createAnalyser`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createAnalyser", throws))]
    pub fn create_analyser(&self) -> Result<AnalyserNode, JsError> {
        match self.absent {}
    }
}

impl BaseAudioContext {
    /// `BaseAudioContext.createBiquadFilter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createBiquadFilter", throws))]
    pub fn create_biquad_filter(&self) -> Result<BiquadFilterNode, JsError> {
        match self.absent {}
    }

    /// `BaseAudioContext.createBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createBuffer", throws))]
    pub fn create_buffer(
        &self,
        number_of_channels: u32,
        length: u32,
        sample_rate: f32,
    ) -> Result<AudioBuffer, JsError> {
        let _ = (number_of_channels, length, sample_rate);
        match self.absent {}
    }

    /// `BaseAudioContext.createBufferSource`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createBufferSource", throws))]
    pub fn create_buffer_source(&self) -> Result<AudioBufferSourceNode, JsError> {
        match self.absent {}
    }

    /// `BaseAudioContext.createChannelMerger`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createChannelMerger", throws))]
    pub fn create_channel_merger(&self) -> Result<ChannelMergerNode, JsError> {
        match self.absent {}
    }

    /// `BaseAudioContext.createChannelMerger`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createChannelMerger", throws))]
    pub fn create_channel_merger_with_number_of_inputs(
        &self,
        number_of_inputs: u32,
    ) -> Result<ChannelMergerNode, JsError> {
        let _ = number_of_inputs;
        match self.absent {}
    }

    /// `BaseAudioContext.createChannelSplitter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createChannelSplitter", throws))]
    pub fn create_channel_splitter(&self) -> Result<ChannelSplitterNode, JsError> {
        match self.absent {}
    }

    /// `BaseAudioContext.createChannelSplitter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createChannelSplitter", throws))]
    pub fn create_channel_splitter_with_number_of_outputs(
        &self,
        number_of_outputs: u32,
    ) -> Result<ChannelSplitterNode, JsError> {
        let _ = number_of_outputs;
        match self.absent {}
    }

    /// `BaseAudioContext.createConstantSource`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createConstantSource", throws))]
    pub fn create_constant_source(&self) -> Result<ConstantSourceNode, JsError> {
        match self.absent {}
    }

    /// `BaseAudioContext.createConvolver`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createConvolver", throws))]
    pub fn create_convolver(&self) -> Result<ConvolverNode, JsError> {
        match self.absent {}
    }

    /// `BaseAudioContext.createDelay`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createDelay", throws))]
    pub fn create_delay(&self) -> Result<DelayNode, JsError> {
        match self.absent {}
    }
}
