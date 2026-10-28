// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `OffscreenRenderingContext` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum OffscreenRenderingContext {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "OffscreenCanvasRenderingContext2D")
    )]
    OffscreenCanvasRenderingContext2D(OffscreenCanvasRenderingContext2D),
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "ImageBitmapRenderingContext")
    )]
    ImageBitmapRenderingContext(ImageBitmapRenderingContext),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLRenderingContext"))]
    WebGlRenderingContext(WebGlRenderingContext),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGL2RenderingContext"))]
    WebGl2RenderingContext(WebGl2RenderingContext),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUCanvasContext"))]
    GpuCanvasContext(GpuCanvasContext),
}

impl From<OffscreenCanvasRenderingContext2D> for OffscreenRenderingContext {
    fn from(value: OffscreenCanvasRenderingContext2D) -> Self {
        OffscreenRenderingContext::OffscreenCanvasRenderingContext2D(value)
    }
}

impl From<ImageBitmapRenderingContext> for OffscreenRenderingContext {
    fn from(value: ImageBitmapRenderingContext) -> Self {
        OffscreenRenderingContext::ImageBitmapRenderingContext(value)
    }
}

impl From<WebGlRenderingContext> for OffscreenRenderingContext {
    fn from(value: WebGlRenderingContext) -> Self {
        OffscreenRenderingContext::WebGlRenderingContext(value)
    }
}

impl From<WebGl2RenderingContext> for OffscreenRenderingContext {
    fn from(value: WebGl2RenderingContext) -> Self {
        OffscreenRenderingContext::WebGl2RenderingContext(value)
    }
}

impl From<GpuCanvasContext> for OffscreenRenderingContext {
    fn from(value: GpuCanvasContext) -> Self {
        OffscreenRenderingContext::GpuCanvasContext(value)
    }
}

/// One of the platform's types the union `FileOrStringOrFormData` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum FileOrStringOrFormData {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "File"))]
    File(File),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FormData"))]
    FormData(FormData),
}

impl From<File> for FileOrStringOrFormData {
    fn from(value: File) -> Self {
        FileOrStringOrFormData::File(value)
    }
}

impl From<String> for FileOrStringOrFormData {
    fn from(value: String) -> Self {
        FileOrStringOrFormData::String(value)
    }
}

impl From<&str> for FileOrStringOrFormData {
    fn from(value: &str) -> Self {
        FileOrStringOrFormData::String(value.to_string())
    }
}

impl From<FormData> for FileOrStringOrFormData {
    fn from(value: FormData) -> Self {
        FileOrStringOrFormData::FormData(value)
    }
}

/// One of the platform's types the union `TimerHandler` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum TimerHandler {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    Function(JsFunction),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TrustedScript"))]
    TrustedScript(TrustedScript),
}

impl From<String> for TimerHandler {
    fn from(value: String) -> Self {
        TimerHandler::String(value)
    }
}

impl From<&str> for TimerHandler {
    fn from(value: &str) -> Self {
        TimerHandler::String(value.to_string())
    }
}

impl From<JsFunction> for TimerHandler {
    fn from(value: JsFunction) -> Self {
        TimerHandler::Function(value)
    }
}

impl From<TrustedScript> for TimerHandler {
    fn from(value: TrustedScript) -> Self {
        TimerHandler::TrustedScript(value)
    }
}

/// One of the platform's types the union `ImageBitmapSource` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum ImageBitmapSource {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLImageElement"))]
    HtmlImageElement(HtmlImageElement),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGImageElement"))]
    SvgImageElement(SvgImageElement),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLVideoElement"))]
    HtmlVideoElement(HtmlVideoElement),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLCanvasElement"))]
    HtmlCanvasElement(HtmlCanvasElement),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ImageBitmap"))]
    ImageBitmap(ImageBitmap),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "OffscreenCanvas"))]
    OffscreenCanvas(OffscreenCanvas),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "VideoFrame"))]
    VideoFrame(VideoFrame),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Blob"))]
    Blob(Blob),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ImageData"))]
    ImageData(ImageData),
}

impl From<HtmlImageElement> for ImageBitmapSource {
    fn from(value: HtmlImageElement) -> Self {
        ImageBitmapSource::HtmlImageElement(value)
    }
}

impl From<SvgImageElement> for ImageBitmapSource {
    fn from(value: SvgImageElement) -> Self {
        ImageBitmapSource::SvgImageElement(value)
    }
}

impl From<HtmlVideoElement> for ImageBitmapSource {
    fn from(value: HtmlVideoElement) -> Self {
        ImageBitmapSource::HtmlVideoElement(value)
    }
}

impl From<HtmlCanvasElement> for ImageBitmapSource {
    fn from(value: HtmlCanvasElement) -> Self {
        ImageBitmapSource::HtmlCanvasElement(value)
    }
}

impl From<ImageBitmap> for ImageBitmapSource {
    fn from(value: ImageBitmap) -> Self {
        ImageBitmapSource::ImageBitmap(value)
    }
}

impl From<OffscreenCanvas> for ImageBitmapSource {
    fn from(value: OffscreenCanvas) -> Self {
        ImageBitmapSource::OffscreenCanvas(value)
    }
}

impl From<VideoFrame> for ImageBitmapSource {
    fn from(value: VideoFrame) -> Self {
        ImageBitmapSource::VideoFrame(value)
    }
}

impl From<Blob> for ImageBitmapSource {
    fn from(value: Blob) -> Self {
        ImageBitmapSource::Blob(value)
    }
}

impl From<ImageData> for ImageBitmapSource {
    fn from(value: ImageData) -> Self {
        ImageBitmapSource::ImageData(value)
    }
}

/// One of the platform's types the union `SanitizerConfigOrSanitizerPresets` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum SanitizerConfigOrSanitizerPresets {
    SanitizerConfig(Box<SanitizerConfig>),
    SanitizerPresets(SanitizerPresets),
}

impl From<SanitizerConfig> for SanitizerConfigOrSanitizerPresets {
    fn from(value: SanitizerConfig) -> Self {
        SanitizerConfigOrSanitizerPresets::SanitizerConfig(Box::new(value))
    }
}

impl From<SanitizerPresets> for SanitizerConfigOrSanitizerPresets {
    fn from(value: SanitizerPresets) -> Self {
        SanitizerConfigOrSanitizerPresets::SanitizerPresets(value)
    }
}
