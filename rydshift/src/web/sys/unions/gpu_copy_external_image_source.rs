// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `GpuCopyExternalImageSource` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum GpuCopyExternalImageSource {
    ImageBitmap(ImageBitmap),
    ImageData(ImageData),
    HtmlImageElement(HtmlImageElement),
    HtmlVideoElement(HtmlVideoElement),
    VideoFrame(VideoFrame),
    HtmlCanvasElement(HtmlCanvasElement),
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
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum GpuOrigin2D {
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

/// One of the platform's types the union `UrlPatternCompatible` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum UrlPatternCompatible {
    String(String),
    UrlPatternInit(Box<UrlPatternInit>),
    UrlPattern(UrlPattern),
}

impl From<String> for UrlPatternCompatible {
    fn from(value: String) -> Self {
        UrlPatternCompatible::String(value)
    }
}

impl From<&str> for UrlPatternCompatible {
    fn from(value: &str) -> Self {
        UrlPatternCompatible::String(value.to_string())
    }
}

impl From<UrlPatternInit> for UrlPatternCompatible {
    fn from(value: UrlPatternInit) -> Self {
        UrlPatternCompatible::UrlPatternInit(Box::new(value))
    }
}

impl From<UrlPattern> for UrlPatternCompatible {
    fn from(value: UrlPattern) -> Self {
        UrlPatternCompatible::UrlPattern(value)
    }
}

/// One of the platform's types the union `GpuBindingResource` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum GpuBindingResource {
    GpuSampler(GpuSampler),
    GpuTexture(GpuTexture),
    GpuTextureView(GpuTextureView),
    GpuBuffer(GpuBuffer),
    GpuBufferBinding(Box<GpuBufferBinding>),
    GpuExternalTexture(GpuExternalTexture),
}

impl From<GpuSampler> for GpuBindingResource {
    fn from(value: GpuSampler) -> Self {
        GpuBindingResource::GpuSampler(value)
    }
}

impl From<GpuTexture> for GpuBindingResource {
    fn from(value: GpuTexture) -> Self {
        GpuBindingResource::GpuTexture(value)
    }
}

impl From<GpuTextureView> for GpuBindingResource {
    fn from(value: GpuTextureView) -> Self {
        GpuBindingResource::GpuTextureView(value)
    }
}

impl From<GpuBuffer> for GpuBindingResource {
    fn from(value: GpuBuffer) -> Self {
        GpuBindingResource::GpuBuffer(value)
    }
}

impl From<GpuBufferBinding> for GpuBindingResource {
    fn from(value: GpuBufferBinding) -> Self {
        GpuBindingResource::GpuBufferBinding(Box::new(value))
    }
}

impl From<GpuExternalTexture> for GpuBindingResource {
    fn from(value: GpuExternalTexture) -> Self {
        GpuBindingResource::GpuExternalTexture(value)
    }
}

/// One of the platform's types the union `GpuTextureOrGpuTextureView` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum GpuTextureOrGpuTextureView {
    GpuTexture(GpuTexture),
    GpuTextureView(GpuTextureView),
}

impl From<GpuTexture> for GpuTextureOrGpuTextureView {
    fn from(value: GpuTexture) -> Self {
        GpuTextureOrGpuTextureView::GpuTexture(value)
    }
}

impl From<GpuTextureView> for GpuTextureOrGpuTextureView {
    fn from(value: GpuTextureView) -> Self {
        GpuTextureOrGpuTextureView::GpuTextureView(value)
    }
}
