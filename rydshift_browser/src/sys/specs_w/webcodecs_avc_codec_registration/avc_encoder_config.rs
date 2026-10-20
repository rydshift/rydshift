// What `webcodecs-avc-codec-registration` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `AvcEncoderConfig`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AvcEncoderConfig {
    #[cfg_attr(rydshift, rydshift::host(member = "format"))]
    pub format: Option<AvcBitstreamFormat>,
}

/// The enumeration `AvcBitstreamFormat`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AvcBitstreamFormat {
    #[cfg_attr(rydshift, rydshift::host(value = "annexb"))]
    Annexb,
    #[cfg_attr(rydshift, rydshift::host(value = "avc"))]
    Avc,
}

/// The dictionary `VideoEncoderEncodeOptionsForAvc`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct VideoEncoderEncodeOptionsForAvc {
    #[cfg_attr(rydshift, rydshift::host(member = "quantizer"))]
    pub quantizer: Option<Option<u16>>,
}
