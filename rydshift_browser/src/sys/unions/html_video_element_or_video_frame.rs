// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `HtmlVideoElementOrVideoFrame` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum HtmlVideoElementOrVideoFrame {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLVideoElement"))]
    HtmlVideoElement(HtmlVideoElement),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "VideoFrame"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum GpuPipelineLayoutOrGpuAutoLayoutMode {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUPipelineLayout"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum GpuOrigin3D {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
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

/// One of the platform's types the union `GpuCopyExternalImageSource` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum GpuCopyExternalImageSource {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ImageBitmap"))]
    ImageBitmap(ImageBitmap),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ImageData"))]
    ImageData(ImageData),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLImageElement"))]
    HtmlImageElement(HtmlImageElement),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLVideoElement"))]
    HtmlVideoElement(HtmlVideoElement),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "VideoFrame"))]
    VideoFrame(VideoFrame),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLCanvasElement"))]
    HtmlCanvasElement(HtmlCanvasElement),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "OffscreenCanvas"))]
    OffscreenCanvas(OffscreenCanvas),
}

impl From<ImageBitmap> for GpuCopyExternalImageSource {
    fn from(value: ImageBitmap) -> Self {
        GpuCopyExternalImageSource::ImageBitmap(value)
    }
}

impl From<ImageData> for GpuCopyExternalImageSource {
    fn from(value: ImageData) -> Self {
        GpuCopyExternalImageSource::ImageData(value)
    }
}

impl From<HtmlImageElement> for GpuCopyExternalImageSource {
    fn from(value: HtmlImageElement) -> Self {
        GpuCopyExternalImageSource::HtmlImageElement(value)
    }
}

impl From<HtmlVideoElement> for GpuCopyExternalImageSource {
    fn from(value: HtmlVideoElement) -> Self {
        GpuCopyExternalImageSource::HtmlVideoElement(value)
    }
}

impl From<VideoFrame> for GpuCopyExternalImageSource {
    fn from(value: VideoFrame) -> Self {
        GpuCopyExternalImageSource::VideoFrame(value)
    }
}

impl From<HtmlCanvasElement> for GpuCopyExternalImageSource {
    fn from(value: HtmlCanvasElement) -> Self {
        GpuCopyExternalImageSource::HtmlCanvasElement(value)
    }
}

impl From<OffscreenCanvas> for GpuCopyExternalImageSource {
    fn from(value: OffscreenCanvas) -> Self {
        GpuCopyExternalImageSource::OffscreenCanvas(value)
    }
}

/// One of the platform's types the union `GpuOrigin2D` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum GpuOrigin2D {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    GpuIntegerCoordinateSequence(Vec<u32>),
    GpuOrigin2DDict(Box<GpuOrigin2DDict>),
}

impl From<Vec<u32>> for GpuOrigin2D {
    fn from(value: Vec<u32>) -> Self {
        GpuOrigin2D::GpuIntegerCoordinateSequence(value)
    }
}

impl From<GpuOrigin2DDict> for GpuOrigin2D {
    fn from(value: GpuOrigin2DDict) -> Self {
        GpuOrigin2D::GpuOrigin2DDict(Box::new(value))
    }
}

/// One of the platform's types the union `UnrestrictedDoubleOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum UnrestrictedDoubleOrString {
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
    UnrestrictedDouble(f64),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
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

/// One of the platform's types the union `DoubleOrDoubleSequence` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum DoubleOrDoubleSequence {
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
    Double(f64),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    DoubleSequence(Vec<f64>),
}

impl From<f64> for DoubleOrDoubleSequence {
    fn from(value: f64) -> Self {
        DoubleOrDoubleSequence::Double(value)
    }
}

impl From<Vec<f64>> for DoubleOrDoubleSequence {
    fn from(value: Vec<f64>) -> Self {
        DoubleOrDoubleSequence::DoubleSequence(value)
    }
}
