// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl AudioData {
    /// `new AudioData(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioData.AudioData`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "AudioData", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::AudioData,
        init: &AudioDataInit,
    ) -> Result<AudioData, JsError> {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `AudioData.format`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioData.format`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "format"))]
    pub fn format(&self) -> Option<AudioSampleFormat> {
        match self.absent {}
    }

    /// `AudioData.sampleRate`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioData.sampleRate`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sampleRate"))]
    pub fn sample_rate(&self) -> f32 {
        match self.absent {}
    }

    /// `AudioData.numberOfFrames`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioData.numberOfFrames`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "numberOfFrames"))]
    pub fn number_of_frames(&self) -> u32 {
        match self.absent {}
    }

    /// `AudioData.numberOfChannels`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioData.numberOfChannels`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "numberOfChannels"))]
    pub fn number_of_channels(&self) -> u32 {
        match self.absent {}
    }

    /// `AudioData.duration`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioData.duration`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "duration"))]
    pub fn duration(&self) -> u64 {
        match self.absent {}
    }

    /// `AudioData.timestamp`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioData.timestamp`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "timestamp"))]
    pub fn timestamp(&self) -> i64 {
        match self.absent {}
    }

    /// `AudioData.allocationSize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioData.allocationSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "allocationSize", throws))]
    pub fn allocation_size(
        &self,
        options: &AudioDataCopyToOptions,
    ) -> Result<u32, AudioDataAllocationSizeError> {
        let _ = options;
        match self.absent {}
    }

    /// `AudioData.copyTo`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioData.copyTo`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyTo", throws))]
    pub fn copy_to(
        &self,
        destination: &[u8],
        options: &AudioDataCopyToOptions,
    ) -> Result<(), AudioDataCopyToError> {
        let _ = (destination, options);
        match self.absent {}
    }

    /// `AudioData.clone`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioData.clone`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clone", throws))]
    pub fn clone_audio_data(&self) -> Result<AudioData, InvalidStateError> {
        match self.absent {}
    }
}

impl AudioData {
    /// `AudioData.close`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioData.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }
}

/// `VideoFrame`: [MDN](https://developer.mozilla.org/docs/Web/API/VideoFrame).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "VideoFrame"))]
pub struct VideoFrame {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for VideoFrame {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VideoFrame {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VideoFrame {}

impl Handle for VideoFrame {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VideoFrame {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "VideoFrame"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
