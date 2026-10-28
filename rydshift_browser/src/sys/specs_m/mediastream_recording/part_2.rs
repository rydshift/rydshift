// What `mediastream-recording` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl BlobEvent {
    /// `new BlobEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(constructor = "BlobEvent", throws))]
    pub fn new(
        scope: &Window,
        type_: &str,
        event_init_dict: &BlobEventInit,
    ) -> Result<BlobEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `BlobEvent.data`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "data"))]
    pub fn data(&self) -> Blob {
        match self.absent {}
    }

    /// `BlobEvent.timecode`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.BlobEvent.timecode`).
    #[cfg_attr(rydshift, rydshift::web(getter = "timecode"))]
    pub fn timecode(&self, feature: crate::features::BlobEventTimecode) -> f64 {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `MediaRecorderOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct MediaRecorderOptions {
    #[cfg_attr(rydshift, rydshift::web(member = "mimeType"))]
    pub mime_type: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "audioBitsPerSecond"))]
    pub audio_bits_per_second: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "videoBitsPerSecond"))]
    pub video_bits_per_second: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "bitsPerSecond"))]
    pub bits_per_second: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "audioBitrateMode"))]
    pub audio_bitrate_mode: Option<BitrateMode>,
    #[cfg_attr(rydshift, rydshift::web(member = "videoKeyFrameIntervalDuration"))]
    pub video_key_frame_interval_duration: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "videoKeyFrameIntervalCount"))]
    pub video_key_frame_interval_count: Option<u32>,
}

/// The enumeration `RecordingState`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RecordingState {
    #[cfg_attr(rydshift, rydshift::web(value = "inactive"))]
    Inactive,
    #[cfg_attr(rydshift, rydshift::web(value = "recording"))]
    Recording,
    #[cfg_attr(rydshift, rydshift::web(value = "paused"))]
    Paused,
}

/// The enumeration `BitrateMode`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BitrateMode {
    #[cfg_attr(rydshift, rydshift::web(value = "constant"))]
    Constant,
    #[cfg_attr(rydshift, rydshift::web(value = "variable"))]
    Variable,
}

/// The dictionary `BlobEventInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct BlobEventInit {
    #[cfg_attr(rydshift, rydshift::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "data"))]
    pub data: Blob,
    #[cfg_attr(rydshift, rydshift::web(member = "timecode"))]
    pub timecode: Option<f64>,
}
