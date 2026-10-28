// What `webcodecs-flac-codec-registration` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `FlacEncoderConfig`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct FlacEncoderConfig {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "blockSize"))]
    pub block_size: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "compressLevel"))]
    pub compress_level: Option<u32>,
}
