// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl AudioWorkletNode {
    /// `new AudioWorkletNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "AudioWorkletNode", throws))]
    pub fn new(
        scope: &Window,
        context: &BaseAudioContext,
        name: &str,
    ) -> Result<AudioWorkletNode, JsError> {
        let _ = (context, name);
        match scope.absent {}
    }

    /// `new AudioWorkletNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "AudioWorkletNode", throws))]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        name: &str,
        options: &AudioWorkletNodeOptions,
    ) -> Result<AudioWorkletNode, JsError> {
        let _ = (context, name, options);
        match scope.absent {}
    }

    /// `AudioWorkletNode.parameters`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "parameters", throws))]
    pub fn parameters(&self) -> Result<AudioParamMap, JsError> {
        match self.absent {}
    }

    /// `AudioWorkletNode.port`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "port", throws))]
    pub fn port(&self) -> Result<MessagePort, JsError> {
        match self.absent {}
    }

    /// `AudioWorkletNode.onprocessorerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onprocessorerror"))]
    pub fn onprocessorerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `AudioWorkletNode.onprocessorerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onprocessorerror"))]
    pub fn set_onprocessorerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `AudioPlaybackStats`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioPlaybackStats).
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioPlaybackStats`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioPlaybackStats"))]
pub struct AudioPlaybackStats {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for AudioPlaybackStats {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioPlaybackStats {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioPlaybackStats {}

impl Handle for AudioPlaybackStats {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioPlaybackStats {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioPlaybackStats"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AudioPlaybackStats {
    /// `AudioPlaybackStats.underrunDuration`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioPlaybackStats.underrunDuration`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "underrunDuration"))]
    pub fn underrun_duration(&self) -> f64 {
        match self.absent {}
    }

    /// `AudioPlaybackStats.underrunEvents`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioPlaybackStats.underrunEvents`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "underrunEvents"))]
    pub fn underrun_events(&self) -> u32 {
        match self.absent {}
    }

    /// `AudioPlaybackStats.totalDuration`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioPlaybackStats.totalDuration`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "totalDuration"))]
    pub fn total_duration(&self) -> f64 {
        match self.absent {}
    }

    /// `AudioPlaybackStats.averageLatency`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioPlaybackStats.averageLatency`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "averageLatency"))]
    pub fn average_latency(&self) -> f64 {
        match self.absent {}
    }

    /// `AudioPlaybackStats.minimumLatency`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioPlaybackStats.minimumLatency`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "minimumLatency"))]
    pub fn minimum_latency(&self) -> f64 {
        match self.absent {}
    }

    /// `AudioPlaybackStats.maximumLatency`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioPlaybackStats.maximumLatency`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maximumLatency"))]
    pub fn maximum_latency(&self) -> f64 {
        match self.absent {}
    }

    /// `AudioPlaybackStats.resetLatency`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioPlaybackStats.resetLatency`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "resetLatency"))]
    pub fn reset_latency(&self) {
        match self.absent {}
    }

    /// `AudioPlaybackStats.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioPlaybackStats.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// The enumeration `AudioContextState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AudioContextState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "suspended"))]
    Suspended,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "running"))]
    Running,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "closed"))]
    Closed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "interrupted"))]
    Interrupted,
}

/// The dictionary `PeriodicWaveConstraints`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PeriodicWaveConstraints {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "disableNormalization"))]
    pub disable_normalization: Option<bool>,
}

/// The dictionary `AudioContextOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AudioContextOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "latencyHint"))]
    pub latency_hint: Option<AudioContextLatencyCategoryOrDouble>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sampleRate"))]
    pub sample_rate: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sinkId"))]
    pub sink_id: Option<StringOrAudioSinkOptions>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "renderSizeHint"))]
    pub render_size_hint: Option<AudioContextRenderSizeCategoryOrUnsignedLong>,
}
