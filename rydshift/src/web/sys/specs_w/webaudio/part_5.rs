// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl AudioBuffer {
    /// `new AudioBuffer(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "AudioBuffer", throws))]
    pub fn new(scope: &Window, options: &AudioBufferOptions) -> Result<AudioBuffer, JsError> {
        let _ = options;
        match scope.absent {}
    }

    /// `AudioBuffer.sampleRate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sampleRate"))]
    pub fn sample_rate(&self) -> f32 {
        match self.absent {}
    }

    /// `AudioBuffer.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `AudioBuffer.duration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `AudioBuffer.numberOfChannels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "numberOfChannels"))]
    pub fn number_of_channels(&self) -> u32 {
        match self.absent {}
    }

    /// `AudioBuffer.getChannelData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getChannelData", throws))]
    pub fn get_channel_data(&self, channel: u32) -> Result<JsValue, JsError> {
        let _ = channel;
        match self.absent {}
    }

    /// `AudioBuffer.copyFromChannel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyFromChannel", throws))]
    pub fn copy_from_channel(
        &self,
        destination: &JsValue,
        channel_number: u32,
    ) -> Result<(), JsError> {
        let _ = (destination, channel_number);
        match self.absent {}
    }

    /// `AudioBuffer.copyFromChannel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyFromChannel", throws))]
    pub fn copy_from_channel_with_buffer_offset(
        &self,
        destination: &JsValue,
        channel_number: u32,
        buffer_offset: u32,
    ) -> Result<(), JsError> {
        let _ = (destination, channel_number, buffer_offset);
        match self.absent {}
    }

    /// `AudioBuffer.copyToChannel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyToChannel", throws))]
    pub fn copy_to_channel(&self, source: &JsValue, channel_number: u32) -> Result<(), JsError> {
        let _ = (source, channel_number);
        match self.absent {}
    }

    /// `AudioBuffer.copyToChannel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyToChannel", throws))]
    pub fn copy_to_channel_with_buffer_offset(
        &self,
        source: &JsValue,
        channel_number: u32,
        buffer_offset: u32,
    ) -> Result<(), JsError> {
        let _ = (source, channel_number, buffer_offset);
        match self.absent {}
    }
}

/// `AudioNode`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioNode"))]
pub struct AudioNode {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for AudioNode {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for AudioNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioNode {}

impl Handle for AudioNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
