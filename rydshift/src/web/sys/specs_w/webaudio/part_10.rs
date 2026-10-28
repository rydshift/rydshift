// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl AudioBufferSourceNode {
    /// `new AudioBufferSourceNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "AudioBufferSourceNode", throws)
    )]
    pub fn new(
        scope: &Window,
        context: &BaseAudioContext,
    ) -> Result<AudioBufferSourceNode, JsError> {
        let _ = context;
        match scope.absent {}
    }

    /// `new AudioBufferSourceNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "AudioBufferSourceNode", throws)
    )]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &AudioBufferSourceOptions,
    ) -> Result<AudioBufferSourceNode, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `AudioBufferSourceNode.buffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "buffer"))]
    pub fn buffer(&self) -> Option<AudioBuffer> {
        match self.absent {}
    }

    /// `AudioBufferSourceNode.buffer`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "buffer"))]
    pub fn set_buffer(&self, value: Option<&AudioBuffer>) {
        let _ = value;
        match self.absent {}
    }

    /// `AudioBufferSourceNode.playbackRate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "playbackRate"))]
    pub fn playback_rate(&self) -> AudioParam {
        match self.absent {}
    }

    /// `AudioBufferSourceNode.detune`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "detune"))]
    pub fn detune(&self) -> AudioParam {
        match self.absent {}
    }

    /// `AudioBufferSourceNode.loop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "loop"))]
    pub fn loop_(&self) -> bool {
        match self.absent {}
    }

    /// `AudioBufferSourceNode.loop`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "loop"))]
    pub fn set_loop_(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AudioBufferSourceNode.loopStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "loopStart"))]
    pub fn loop_start(&self) -> f64 {
        match self.absent {}
    }

    /// `AudioBufferSourceNode.loopStart`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "loopStart"))]
    pub fn set_loop_start(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl AudioBufferSourceNode {
    /// `AudioBufferSourceNode.loopEnd`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "loopEnd"))]
    pub fn loop_end(&self) -> f64 {
        match self.absent {}
    }

    /// `AudioBufferSourceNode.loopEnd`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "loopEnd"))]
    pub fn set_loop_end(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AudioBufferSourceNode.start`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start", throws))]
    pub fn start(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `AudioBufferSourceNode.start`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start", throws))]
    pub fn start_with_when(&self, when: f64) -> Result<(), JsError> {
        let _ = when;
        match self.absent {}
    }

    /// `AudioBufferSourceNode.start`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start", throws))]
    pub fn start_with_when_and_offset(&self, when: f64, offset: f64) -> Result<(), JsError> {
        let _ = (when, offset);
        match self.absent {}
    }

    /// `AudioBufferSourceNode.start`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start", throws))]
    pub fn start_with_when_and_offset_and_duration(
        &self,
        when: f64,
        offset: f64,
        duration: f64,
    ) -> Result<(), JsError> {
        let _ = (when, offset, duration);
        match self.absent {}
    }
}

/// `AudioDestinationNode`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioDestinationNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioDestinationNode"))]
pub struct AudioDestinationNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for AudioDestinationNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for AudioDestinationNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioDestinationNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioDestinationNode {}

impl Handle for AudioDestinationNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioDestinationNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioDestinationNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AudioDestinationNode {
    /// `AudioDestinationNode.maxChannelCount`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxChannelCount"))]
    pub fn max_channel_count(&self) -> u32 {
        match self.absent {}
    }
}
