// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `RouterSource` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum RouterSource {
    RouterSourceDict(Box<RouterSourceDict>),
    RouterSourceEnum(RouterSourceEnum),
}

impl From<RouterSourceDict> for RouterSource {
    fn from(value: RouterSourceDict) -> Self {
        RouterSource::RouterSourceDict(Box::new(value))
    }
}

impl From<RouterSourceEnum> for RouterSource {
    fn from(value: RouterSourceEnum) -> Self {
        RouterSource::RouterSourceEnum(value)
    }
}

/// One of the platform's types the union `UnrestrictedDoubleOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum UnrestrictedDoubleOrString {
    UnrestrictedDouble(f64),
    String(String),
}

impl From<f64> for UnrestrictedDoubleOrString {
    fn from(value: f64) -> Self {
        UnrestrictedDoubleOrString::UnrestrictedDouble(value)
    }
}

impl From<String> for UnrestrictedDoubleOrString {
    fn from(value: String) -> Self {
        UnrestrictedDoubleOrString::String(value)
    }
}

impl From<&str> for UnrestrictedDoubleOrString {
    fn from(value: &str) -> Self {
        UnrestrictedDoubleOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `AudioContextLatencyCategoryOrDouble` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum AudioContextLatencyCategoryOrDouble {
    AudioContextLatencyCategory(AudioContextLatencyCategory),
    Double(f64),
}

impl From<AudioContextLatencyCategory> for AudioContextLatencyCategoryOrDouble {
    fn from(value: AudioContextLatencyCategory) -> Self {
        AudioContextLatencyCategoryOrDouble::AudioContextLatencyCategory(value)
    }
}

impl From<f64> for AudioContextLatencyCategoryOrDouble {
    fn from(value: f64) -> Self {
        AudioContextLatencyCategoryOrDouble::Double(value)
    }
}

/// One of the platform's types the union `AudioContextRenderSizeCategoryOrUnsignedLong` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum AudioContextRenderSizeCategoryOrUnsignedLong {
    AudioContextRenderSizeCategory(AudioContextRenderSizeCategory),
    UnsignedLong(u32),
}

impl From<AudioContextRenderSizeCategory> for AudioContextRenderSizeCategoryOrUnsignedLong {
    fn from(value: AudioContextRenderSizeCategory) -> Self {
        AudioContextRenderSizeCategoryOrUnsignedLong::AudioContextRenderSizeCategory(value)
    }
}

impl From<u32> for AudioContextRenderSizeCategoryOrUnsignedLong {
    fn from(value: u32) -> Self {
        AudioContextRenderSizeCategoryOrUnsignedLong::UnsignedLong(value)
    }
}

/// One of the platform's types the union `ImageBufferSource` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum ImageBufferSource {
    AllowSharedBufferSource(Vec<u8>),
    ReadableStream(ReadableStream),
}

impl From<Vec<u8>> for ImageBufferSource {
    fn from(value: Vec<u8>) -> Self {
        ImageBufferSource::AllowSharedBufferSource(value)
    }
}

impl From<ReadableStream> for ImageBufferSource {
    fn from(value: ReadableStream) -> Self {
        ImageBufferSource::ReadableStream(value)
    }
}

/// One of the platform's types the union `HtmlVideoElementOrVideoFrame` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum HtmlVideoElementOrVideoFrame {
    HtmlVideoElement(HtmlVideoElement),
    VideoFrame(VideoFrame),
}

impl From<HtmlVideoElement> for HtmlVideoElementOrVideoFrame {
    fn from(value: HtmlVideoElement) -> Self {
        HtmlVideoElementOrVideoFrame::HtmlVideoElement(value)
    }
}

impl From<VideoFrame> for HtmlVideoElementOrVideoFrame {
    fn from(value: VideoFrame) -> Self {
        HtmlVideoElementOrVideoFrame::VideoFrame(value)
    }
}

/// One of the platform's types the union `GpuPipelineLayoutOrGpuAutoLayoutMode` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum GpuPipelineLayoutOrGpuAutoLayoutMode {
    GpuPipelineLayout(GpuPipelineLayout),
    GpuAutoLayoutMode(GpuAutoLayoutMode),
}

impl From<GpuPipelineLayout> for GpuPipelineLayoutOrGpuAutoLayoutMode {
    fn from(value: GpuPipelineLayout) -> Self {
        GpuPipelineLayoutOrGpuAutoLayoutMode::GpuPipelineLayout(value)
    }
}

impl From<GpuAutoLayoutMode> for GpuPipelineLayoutOrGpuAutoLayoutMode {
    fn from(value: GpuAutoLayoutMode) -> Self {
        GpuPipelineLayoutOrGpuAutoLayoutMode::GpuAutoLayoutMode(value)
    }
}

/// One of the platform's types the union `GpuOrigin3D` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum GpuOrigin3D {
    GpuIntegerCoordinateSequence(Vec<u32>),
    GpuOrigin3DDict(Box<GpuOrigin3DDict>),
}

impl From<Vec<u32>> for GpuOrigin3D {
    fn from(value: Vec<u32>) -> Self {
        GpuOrigin3D::GpuIntegerCoordinateSequence(value)
    }
}

impl From<GpuOrigin3DDict> for GpuOrigin3D {
    fn from(value: GpuOrigin3DDict) -> Self {
        GpuOrigin3D::GpuOrigin3DDict(Box::new(value))
    }
}
