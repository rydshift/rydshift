// What `webcodecs-hevc-codec-registration` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `HevcEncoderConfig`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct HevcEncoderConfig {
    #[cfg_attr(rydshift, rydshift::host(member = "format"))]
    pub format: Option<HevcBitstreamFormat>,
}

/// The enumeration `HevcBitstreamFormat`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HevcBitstreamFormat {
    #[cfg_attr(rydshift, rydshift::host(value = "annexb"))]
    Annexb,
    #[cfg_attr(rydshift, rydshift::host(value = "hevc"))]
    Hevc,
}

/// The dictionary `VideoEncoderEncodeOptionsForHevc`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct VideoEncoderEncodeOptionsForHevc {
    #[cfg_attr(rydshift, rydshift::host(member = "quantizer"))]
    pub quantizer: Option<Option<u16>>,
}
