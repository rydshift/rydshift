// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `AudioEncoderConfig`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct AudioEncoderConfig {
    #[cfg_attr(rydshift, rydshift::web(member = "codec"))]
    pub codec: String,
    #[cfg_attr(rydshift, rydshift::web(member = "sampleRate"))]
    pub sample_rate: u32,
    #[cfg_attr(rydshift, rydshift::web(member = "numberOfChannels"))]
    pub number_of_channels: u32,
    #[cfg_attr(rydshift, rydshift::web(member = "bitrate"))]
    pub bitrate: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "bitrateMode"))]
    pub bitrate_mode:
        Option<crate::Detected<crate::features::AudioEncoderConfigBitrateMode, BitrateMode>>,
    #[cfg_attr(rydshift, rydshift::web(member = "aac"))]
    pub aac: Option<AacEncoderConfig>,
    #[cfg_attr(rydshift, rydshift::web(member = "flac"))]
    pub flac: Option<FlacEncoderConfig>,
    #[cfg_attr(rydshift, rydshift::web(member = "opus"))]
    pub opus: Option<crate::Detected<crate::features::AudioEncoderConfigOpus, OpusEncoderConfig>>,
}

/// The dictionary `AudioEncoderSupport`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct AudioEncoderSupport {
    #[cfg_attr(rydshift, rydshift::web(member = "supported"))]
    pub supported: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "config"))]
    pub config: Option<AudioEncoderConfig>,
}

/// The dictionary `VideoEncoderInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct VideoEncoderInit {
    #[cfg_attr(rydshift, rydshift::web(member = "output"))]
    pub output: JsFunction,
    #[cfg_attr(rydshift, rydshift::web(member = "error"))]
    pub error: JsFunction,
}

/// The dictionary `VideoEncoderConfig`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct VideoEncoderConfig {
    #[cfg_attr(rydshift, rydshift::web(member = "codec"))]
    pub codec: String,
    #[cfg_attr(rydshift, rydshift::web(member = "width"))]
    pub width: u32,
    #[cfg_attr(rydshift, rydshift::web(member = "height"))]
    pub height: u32,
    #[cfg_attr(rydshift, rydshift::web(member = "displayWidth"))]
    pub display_width: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "displayHeight"))]
    pub display_height: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "bitrate"))]
    pub bitrate: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "framerate"))]
    pub framerate: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "hardwareAcceleration"))]
    pub hardware_acceleration: Option<HardwareAcceleration>,
    #[cfg_attr(rydshift, rydshift::web(member = "alpha"))]
    pub alpha: Option<AlphaOption>,
    #[cfg_attr(rydshift, rydshift::web(member = "scalabilityMode"))]
    pub scalability_mode: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "bitrateMode"))]
    pub bitrate_mode: Option<VideoEncoderBitrateMode>,
    #[cfg_attr(rydshift, rydshift::web(member = "latencyMode"))]
    pub latency_mode: Option<LatencyMode>,
    #[cfg_attr(rydshift, rydshift::web(member = "contentHint"))]
    pub content_hint: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "avc"))]
    pub avc: Option<AvcEncoderConfig>,
    #[cfg_attr(rydshift, rydshift::web(member = "hevc"))]
    pub hevc: Option<HevcEncoderConfig>,
}

/// The dictionary `VideoEncoderEncodeOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct VideoEncoderEncodeOptions {
    #[cfg_attr(rydshift, rydshift::web(member = "keyFrame"))]
    pub key_frame: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "av1"))]
    pub av_1: Option<VideoEncoderEncodeOptionsForAv1>,
    #[cfg_attr(rydshift, rydshift::web(member = "avc"))]
    pub avc: Option<VideoEncoderEncodeOptionsForAvc>,
    #[cfg_attr(rydshift, rydshift::web(member = "hevc"))]
    pub hevc: Option<VideoEncoderEncodeOptionsForHevc>,
    #[cfg_attr(rydshift, rydshift::web(member = "vp9"))]
    pub vp_9: Option<VideoEncoderEncodeOptionsForVp9>,
}

/// The dictionary `VideoEncoderSupport`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct VideoEncoderSupport {
    #[cfg_attr(rydshift, rydshift::web(member = "supported"))]
    pub supported: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "config"))]
    pub config: Option<VideoEncoderConfig>,
}

/// The dictionary `EncodedAudioChunkInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct EncodedAudioChunkInit {
    #[cfg_attr(rydshift, rydshift::web(member = "type"))]
    pub type_: EncodedAudioChunkType,
    #[cfg_attr(rydshift, rydshift::web(member = "timestamp"))]
    pub timestamp: i64,
    #[cfg_attr(rydshift, rydshift::web(member = "duration"))]
    pub duration: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "data"))]
    pub data: Vec<u8>,
    #[cfg_attr(rydshift, rydshift::web(member = "transfer"))]
    pub transfer: Option<Vec<JsValue>>,
}

/// The enumeration `EncodedAudioChunkType`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EncodedAudioChunkType {
    #[cfg_attr(rydshift, rydshift::web(value = "key"))]
    Key,
    #[cfg_attr(rydshift, rydshift::web(value = "delta"))]
    Delta,
}

/// The dictionary `EncodedVideoChunkInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct EncodedVideoChunkInit {
    #[cfg_attr(rydshift, rydshift::web(member = "type"))]
    pub type_: EncodedVideoChunkType,
    #[cfg_attr(rydshift, rydshift::web(member = "timestamp"))]
    pub timestamp: i64,
    #[cfg_attr(rydshift, rydshift::web(member = "duration"))]
    pub duration: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "data"))]
    pub data: Vec<u8>,
    #[cfg_attr(rydshift, rydshift::web(member = "transfer"))]
    pub transfer: Option<Vec<JsValue>>,
}

/// The enumeration `EncodedVideoChunkType`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EncodedVideoChunkType {
    #[cfg_attr(rydshift, rydshift::web(value = "key"))]
    Key,
    #[cfg_attr(rydshift, rydshift::web(value = "delta"))]
    Delta,
}

/// The dictionary `AudioDataInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct AudioDataInit {
    #[cfg_attr(rydshift, rydshift::web(member = "format"))]
    pub format: AudioSampleFormat,
    #[cfg_attr(rydshift, rydshift::web(member = "sampleRate"))]
    pub sample_rate: f32,
    #[cfg_attr(rydshift, rydshift::web(member = "numberOfFrames"))]
    pub number_of_frames: u32,
    #[cfg_attr(rydshift, rydshift::web(member = "numberOfChannels"))]
    pub number_of_channels: u32,
    #[cfg_attr(rydshift, rydshift::web(member = "timestamp"))]
    pub timestamp: i64,
    #[cfg_attr(rydshift, rydshift::web(member = "data"))]
    pub data: Vec<u8>,
    #[cfg_attr(rydshift, rydshift::web(member = "transfer"))]
    pub transfer: Option<Vec<JsValue>>,
}

/// The enumeration `AudioSampleFormat`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AudioSampleFormat {
    #[cfg_attr(rydshift, rydshift::web(value = "u8"))]
    U8,
    #[cfg_attr(rydshift, rydshift::web(value = "s16"))]
    S16,
    #[cfg_attr(rydshift, rydshift::web(value = "s32"))]
    S32,
    #[cfg_attr(rydshift, rydshift::web(value = "f32"))]
    F32,
    #[cfg_attr(rydshift, rydshift::web(value = "u8-planar"))]
    U8Planar,
    #[cfg_attr(rydshift, rydshift::web(value = "s16-planar"))]
    S16Planar,
    #[cfg_attr(rydshift, rydshift::web(value = "s32-planar"))]
    S32Planar,
    #[cfg_attr(rydshift, rydshift::web(value = "f32-planar"))]
    F32Planar,
}
