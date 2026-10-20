// What `webcodecs-aac-codec-registration` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `AacEncoderConfig`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AacEncoderConfig {
    #[cfg_attr(rydshift, rydshift::host(member = "format"))]
    pub format: Option<AacBitstreamFormat>,
}

/// The enumeration `AacBitstreamFormat`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AacBitstreamFormat {
    #[cfg_attr(rydshift, rydshift::host(value = "aac"))]
    Aac,
    #[cfg_attr(rydshift, rydshift::host(value = "adts"))]
    Adts,
}
