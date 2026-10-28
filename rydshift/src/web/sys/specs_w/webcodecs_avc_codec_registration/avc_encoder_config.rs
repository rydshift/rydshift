// What `webcodecs-avc-codec-registration` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `AvcEncoderConfig`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AvcEncoderConfig {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: Option<AvcBitstreamFormat>,
}

/// The enumeration `AvcBitstreamFormat`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AvcBitstreamFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "annexb"))]
    Annexb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "avc"))]
    Avc,
}

/// The dictionary `VideoEncoderEncodeOptionsForAvc`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct VideoEncoderEncodeOptionsForAvc {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "quantizer"))]
    pub quantizer: Option<Option<u16>>,
}
