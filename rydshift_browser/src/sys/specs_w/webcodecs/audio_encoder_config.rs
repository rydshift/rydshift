// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `AudioEncoderConfig`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct AudioEncoderConfig {
    #[cfg_attr(rydshift, rydshift::host(member = "codec"))]
    pub codec: String,
    #[cfg_attr(rydshift, rydshift::host(member = "sampleRate"))]
    pub sample_rate: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "numberOfChannels"))]
    pub number_of_channels: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "bitrate"))]
    pub bitrate: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "bitrateMode"))]
    pub bitrate_mode:
        Option<crate::Detected<crate::features::AudioEncoderConfigBitrateMode, BitrateMode>>,
    #[cfg_attr(rydshift, rydshift::host(member = "aac"))]
    pub aac: Option<AacEncoderConfig>,
    #[cfg_attr(rydshift, rydshift::host(member = "flac"))]
    pub flac: Option<FlacEncoderConfig>,
    #[cfg_attr(rydshift, rydshift::host(member = "opus"))]
    pub opus: Option<crate::Detected<crate::features::AudioEncoderConfigOpus, OpusEncoderConfig>>,
}

/// The dictionary `AudioEncoderSupport`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AudioEncoderSupport {
    #[cfg_attr(rydshift, rydshift::host(member = "supported"))]
    pub supported: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "config"))]
    pub config: Option<AudioEncoderConfig>,
}

/// The dictionary `VideoEncoderInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct VideoEncoderInit {
    #[cfg_attr(rydshift, rydshift::host(member = "output"))]
    pub output: JsFunction,
    #[cfg_attr(rydshift, rydshift::host(member = "error"))]
    pub error: JsFunction,
}

/// The dictionary `VideoEncoderConfig`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct VideoEncoderConfig {
    #[cfg_attr(rydshift, rydshift::host(member = "codec"))]
    pub codec: String,
    #[cfg_attr(rydshift, rydshift::host(member = "width"))]
    pub width: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "height"))]
    pub height: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "displayWidth"))]
    pub display_width: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "displayHeight"))]
    pub display_height: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "bitrate"))]
    pub bitrate: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "framerate"))]
    pub framerate: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "hardwareAcceleration"))]
    pub hardware_acceleration: Option<HardwareAcceleration>,
    #[cfg_attr(rydshift, rydshift::host(member = "alpha"))]
    pub alpha: Option<AlphaOption>,
    #[cfg_attr(rydshift, rydshift::host(member = "scalabilityMode"))]
    pub scalability_mode: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "bitrateMode"))]
    pub bitrate_mode: Option<VideoEncoderBitrateMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "latencyMode"))]
    pub latency_mode: Option<LatencyMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "contentHint"))]
    pub content_hint: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "hevc"))]
    pub hevc: Option<HevcEncoderConfig>,
    #[cfg_attr(rydshift, rydshift::host(member = "avc"))]
    pub avc: Option<AvcEncoderConfig>,
}

/// The dictionary `VideoEncoderEncodeOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct VideoEncoderEncodeOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "keyFrame"))]
    pub key_frame: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "hevc"))]
    pub hevc: Option<VideoEncoderEncodeOptionsForHevc>,
    #[cfg_attr(rydshift, rydshift::host(member = "av1"))]
    pub av_1: Option<VideoEncoderEncodeOptionsForAv1>,
    #[cfg_attr(rydshift, rydshift::host(member = "avc"))]
    pub avc: Option<VideoEncoderEncodeOptionsForAvc>,
    #[cfg_attr(rydshift, rydshift::host(member = "vp9"))]
    pub vp_9: Option<VideoEncoderEncodeOptionsForVp9>,
}

/// The dictionary `VideoEncoderSupport`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct VideoEncoderSupport {
    #[cfg_attr(rydshift, rydshift::host(member = "supported"))]
    pub supported: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "config"))]
    pub config: Option<VideoEncoderConfig>,
}

/// The dictionary `EncodedAudioChunkInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct EncodedAudioChunkInit {
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: EncodedAudioChunkType,
    #[cfg_attr(rydshift, rydshift::host(member = "timestamp"))]
    pub timestamp: i64,
    #[cfg_attr(rydshift, rydshift::host(member = "duration"))]
    pub duration: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "data"))]
    pub data: Vec<u8>,
    #[cfg_attr(rydshift, rydshift::host(member = "transfer"))]
    pub transfer: Option<Vec<JsValue>>,
}

/// The enumeration `EncodedAudioChunkType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EncodedAudioChunkType {
    #[cfg_attr(rydshift, rydshift::host(value = "key"))]
    Key,
    #[cfg_attr(rydshift, rydshift::host(value = "delta"))]
    Delta,
}

/// The dictionary `EncodedVideoChunkInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct EncodedVideoChunkInit {
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: EncodedVideoChunkType,
    #[cfg_attr(rydshift, rydshift::host(member = "timestamp"))]
    pub timestamp: i64,
    #[cfg_attr(rydshift, rydshift::host(member = "duration"))]
    pub duration: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "data"))]
    pub data: Vec<u8>,
    #[cfg_attr(rydshift, rydshift::host(member = "transfer"))]
    pub transfer: Option<Vec<JsValue>>,
}

/// The dictionary `AudioDataInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct AudioDataInit {
    #[cfg_attr(rydshift, rydshift::host(member = "format"))]
    pub format: AudioSampleFormat,
    #[cfg_attr(rydshift, rydshift::host(member = "sampleRate"))]
    pub sample_rate: f32,
    #[cfg_attr(rydshift, rydshift::host(member = "numberOfFrames"))]
    pub number_of_frames: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "numberOfChannels"))]
    pub number_of_channels: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "timestamp"))]
    pub timestamp: i64,
    #[cfg_attr(rydshift, rydshift::host(member = "data"))]
    pub data: Vec<u8>,
    #[cfg_attr(rydshift, rydshift::host(member = "transfer"))]
    pub transfer: Option<Vec<JsValue>>,
}

/// The enumeration `AudioSampleFormat`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AudioSampleFormat {
    #[cfg_attr(rydshift, rydshift::host(value = "u8"))]
    U8,
    #[cfg_attr(rydshift, rydshift::host(value = "s16"))]
    S16,
    #[cfg_attr(rydshift, rydshift::host(value = "s32"))]
    S32,
    #[cfg_attr(rydshift, rydshift::host(value = "f32"))]
    F32,
    #[cfg_attr(rydshift, rydshift::host(value = "u8-planar"))]
    U8Planar,
    #[cfg_attr(rydshift, rydshift::host(value = "s16-planar"))]
    S16Planar,
    #[cfg_attr(rydshift, rydshift::host(value = "s32-planar"))]
    S32Planar,
    #[cfg_attr(rydshift, rydshift::host(value = "f32-planar"))]
    F32Planar,
}

/// The dictionary `AudioDataCopyToOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct AudioDataCopyToOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "planeIndex"))]
    pub plane_index: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "frameOffset"))]
    pub frame_offset: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "frameCount"))]
    pub frame_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "format"))]
    pub format: Option<AudioSampleFormat>,
}
