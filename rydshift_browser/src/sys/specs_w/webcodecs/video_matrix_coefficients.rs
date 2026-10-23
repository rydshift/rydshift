// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `VideoMatrixCoefficients`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VideoMatrixCoefficients {
    #[cfg_attr(rydshift, rydshift::host(value = "rgb"))]
    Rgb,
    #[cfg_attr(rydshift, rydshift::host(value = "bt709"))]
    Bt709,
    #[cfg_attr(rydshift, rydshift::host(value = "bt470bg"))]
    Bt470Bg,
    #[cfg_attr(rydshift, rydshift::host(value = "smpte170m"))]
    Smpte170M,
    #[cfg_attr(rydshift, rydshift::host(value = "bt2020-ncl"))]
    Bt2020Ncl,
}

/// The dictionary `ImageDecoderInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct ImageDecoderInit {
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: String,
    #[cfg_attr(rydshift, rydshift::host(member = "data"))]
    pub data: ImageBufferSource,
    #[cfg_attr(rydshift, rydshift::host(member = "colorSpaceConversion"))]
    pub color_space_conversion: Option<ColorSpaceConversion>,
    #[cfg_attr(rydshift, rydshift::host(member = "desiredWidth"))]
    pub desired_width: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "desiredHeight"))]
    pub desired_height: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "preferAnimation"))]
    pub prefer_animation: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "transfer"))]
    pub transfer: Option<Vec<JsValue>>,
}

/// The dictionary `ImageDecodeResult`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct ImageDecodeResult {
    #[cfg_attr(rydshift, rydshift::host(member = "image"))]
    pub image: VideoFrame,
    #[cfg_attr(rydshift, rydshift::host(member = "complete"))]
    pub complete: bool,
}

/// The dictionary `ImageDecodeOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ImageDecodeOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "frameIndex"))]
    pub frame_index: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "completeFramesOnly"))]
    pub complete_frames_only: Option<bool>,
}

/// The enumeration `HardwareAcceleration`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HardwareAcceleration {
    #[cfg_attr(rydshift, rydshift::host(value = "no-preference"))]
    NoPreference,
    #[cfg_attr(rydshift, rydshift::host(value = "prefer-hardware"))]
    PreferHardware,
    #[cfg_attr(rydshift, rydshift::host(value = "prefer-software"))]
    PreferSoftware,
}

/// The enumeration `AlphaOption`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AlphaOption {
    #[cfg_attr(rydshift, rydshift::host(value = "keep"))]
    Keep,
    #[cfg_attr(rydshift, rydshift::host(value = "discard"))]
    Discard,
}

/// The enumeration `VideoEncoderBitrateMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VideoEncoderBitrateMode {
    #[cfg_attr(rydshift, rydshift::host(value = "constant"))]
    Constant,
    #[cfg_attr(rydshift, rydshift::host(value = "variable"))]
    Variable,
    #[cfg_attr(rydshift, rydshift::host(value = "quantizer"))]
    Quantizer,
}

/// The enumeration `LatencyMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LatencyMode {
    #[cfg_attr(rydshift, rydshift::host(value = "quality"))]
    Quality,
    #[cfg_attr(rydshift, rydshift::host(value = "realtime"))]
    Realtime,
}
