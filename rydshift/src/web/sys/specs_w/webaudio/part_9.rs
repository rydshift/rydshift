// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl AnalyserNode {
    /// `new AnalyserNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "AnalyserNode", throws))]
    pub fn new(scope: &Window, context: &BaseAudioContext) -> Result<AnalyserNode, JsError> {
        let _ = context;
        match scope.absent {}
    }

    /// `new AnalyserNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "AnalyserNode", throws))]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &AnalyserOptions,
    ) -> Result<AnalyserNode, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `AnalyserNode.getFloatFrequencyData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getFloatFrequencyData"))]
    pub fn get_float_frequency_data(&self, array: &JsValue) {
        let _ = array;
        match self.absent {}
    }

    /// `AnalyserNode.getByteFrequencyData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getByteFrequencyData"))]
    pub fn get_byte_frequency_data(&self, array: &[u8]) {
        let _ = array;
        match self.absent {}
    }

    /// `AnalyserNode.getFloatTimeDomainData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getFloatTimeDomainData"))]
    pub fn get_float_time_domain_data(&self, array: &JsValue) {
        let _ = array;
        match self.absent {}
    }

    /// `AnalyserNode.getByteTimeDomainData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getByteTimeDomainData"))]
    pub fn get_byte_time_domain_data(&self, array: &[u8]) {
        let _ = array;
        match self.absent {}
    }

    /// `AnalyserNode.fftSize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fftSize"))]
    pub fn fft_size(&self) -> u32 {
        match self.absent {}
    }

    /// `AnalyserNode.fftSize`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fftSize"))]
    pub fn set_fft_size(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `AnalyserNode.frequencyBinCount`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "frequencyBinCount"))]
    pub fn frequency_bin_count(&self) -> u32 {
        match self.absent {}
    }

    /// `AnalyserNode.minDecibels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "minDecibels"))]
    pub fn min_decibels(&self) -> f64 {
        match self.absent {}
    }
}

impl AnalyserNode {
    /// `AnalyserNode.minDecibels`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "minDecibels"))]
    pub fn set_min_decibels(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AnalyserNode.maxDecibels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxDecibels"))]
    pub fn max_decibels(&self) -> f64 {
        match self.absent {}
    }

    /// `AnalyserNode.maxDecibels`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "maxDecibels"))]
    pub fn set_max_decibels(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AnalyserNode.smoothingTimeConstant`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "smoothingTimeConstant"))]
    pub fn smoothing_time_constant(&self) -> f64 {
        match self.absent {}
    }

    /// `AnalyserNode.smoothingTimeConstant`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "smoothingTimeConstant"))]
    pub fn set_smoothing_time_constant(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

/// `AudioBufferSourceNode`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioBufferSourceNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioBufferSourceNode"))]
pub struct AudioBufferSourceNode {
    pub(in crate::web::sys) parent: AudioScheduledSourceNode,
}

impl std::ops::Deref for AudioBufferSourceNode {
    type Target = AudioScheduledSourceNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioScheduledSourceNode {
        &self.parent
    }
}

impl Clone for AudioBufferSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioBufferSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioBufferSourceNode {}

impl Handle for AudioBufferSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioBufferSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioBufferSourceNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
