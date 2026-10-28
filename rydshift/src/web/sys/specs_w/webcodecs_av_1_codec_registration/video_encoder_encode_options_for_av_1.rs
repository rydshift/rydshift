// What `webcodecs-av1-codec-registration` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `VideoEncoderEncodeOptionsForAv1`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct VideoEncoderEncodeOptionsForAv1 {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "quantizer"))]
    pub quantizer: Option<Option<u16>>,
}
