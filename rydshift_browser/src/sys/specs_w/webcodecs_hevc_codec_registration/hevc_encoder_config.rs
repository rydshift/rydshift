// What `webcodecs-hevc-codec-registration` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `HevcEncoderConfig`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct HevcEncoderConfig {
    #[cfg_attr(rydshift, rydshift::web(member = "format"))]
    pub format: Option<HevcBitstreamFormat>,
}

/// The enumeration `HevcBitstreamFormat`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HevcBitstreamFormat {
    #[cfg_attr(rydshift, rydshift::web(value = "annexb"))]
    Annexb,
    #[cfg_attr(rydshift, rydshift::web(value = "hevc"))]
    Hevc,
}

/// The dictionary `VideoEncoderEncodeOptionsForHevc`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct VideoEncoderEncodeOptionsForHevc {
    #[cfg_attr(rydshift, rydshift::web(member = "quantizer"))]
    pub quantizer: Option<Option<u16>>,
}
