// What `webcodecs-vp9-codec-registration` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `VideoEncoderEncodeOptionsForVp9`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct VideoEncoderEncodeOptionsForVp9 {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "quantizer"))]
    pub quantizer: Option<Option<u16>>,
}
