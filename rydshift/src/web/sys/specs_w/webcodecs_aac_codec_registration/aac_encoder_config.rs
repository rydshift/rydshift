// What `webcodecs-aac-codec-registration` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `AacEncoderConfig`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AacEncoderConfig {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: Option<AacBitstreamFormat>,
}

/// The enumeration `AacBitstreamFormat`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AacBitstreamFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "aac"))]
    Aac,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "adts"))]
    Adts,
}
