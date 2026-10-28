// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `VideoMatrixCoefficients`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VideoMatrixCoefficients {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgb"))]
    Rgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bt709"))]
    Bt709,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bt470bg"))]
    Bt470Bg,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "smpte170m"))]
    Smpte170M,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bt2020-ncl"))]
    Bt2020Ncl,
}

/// The dictionary `ImageDecoderInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct ImageDecoderInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "data"))]
    pub data: ImageBufferSource,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colorSpaceConversion"))]
    pub color_space_conversion: Option<ColorSpaceConversion>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "desiredWidth"))]
    pub desired_width: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "desiredHeight"))]
    pub desired_height: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "preferAnimation"))]
    pub prefer_animation: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "transfer"))]
    pub transfer: Option<Vec<JsValue>>,
}

/// The dictionary `ImageDecodeResult`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct ImageDecodeResult {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "image"))]
    pub image: VideoFrame,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "complete"))]
    pub complete: bool,
}

/// The dictionary `ImageDecodeOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ImageDecodeOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "frameIndex"))]
    pub frame_index: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "completeFramesOnly"))]
    pub complete_frames_only: Option<bool>,
}

/// The enumeration `HardwareAcceleration`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HardwareAcceleration {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "no-preference"))]
    NoPreference,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "prefer-hardware"))]
    PreferHardware,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "prefer-software"))]
    PreferSoftware,
}

/// The enumeration `AlphaOption`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AlphaOption {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "keep"))]
    Keep,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "discard"))]
    Discard,
}

/// The enumeration `VideoEncoderBitrateMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VideoEncoderBitrateMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "constant"))]
    Constant,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "variable"))]
    Variable,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "quantizer"))]
    Quantizer,
}

/// The enumeration `LatencyMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LatencyMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "quality"))]
    Quality,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "realtime"))]
    Realtime,
}
