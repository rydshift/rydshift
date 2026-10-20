// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `UnrestrictedDoubleOrDomPointInitOrValueSequence` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum UnrestrictedDoubleOrDomPointInitOrValueSequence {
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
    UnrestrictedDouble(f64),
    DomPointInit(Box<DomPointInit>),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    ValueSequence(Vec<UnrestrictedDoubleOrDomPointInit>),
}

impl From<f64> for UnrestrictedDoubleOrDomPointInitOrValueSequence {
    fn from(value: f64) -> Self {
        UnrestrictedDoubleOrDomPointInitOrValueSequence::UnrestrictedDouble(value)
    }
}

impl From<DomPointInit> for UnrestrictedDoubleOrDomPointInitOrValueSequence {
    fn from(value: DomPointInit) -> Self {
        UnrestrictedDoubleOrDomPointInitOrValueSequence::DomPointInit(Box::new(value))
    }
}

impl From<Vec<UnrestrictedDoubleOrDomPointInit>>
    for UnrestrictedDoubleOrDomPointInitOrValueSequence
{
    fn from(value: Vec<UnrestrictedDoubleOrDomPointInit>) -> Self {
        UnrestrictedDoubleOrDomPointInitOrValueSequence::ValueSequence(value)
    }
}

/// One of the platform's types the union `Path2DOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum Path2DOrString {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Path2D"))]
    Path2D(Path2D),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<Path2D> for Path2DOrString {
    fn from(value: Path2D) -> Self {
        Path2DOrString::Path2D(value)
    }
}

impl From<String> for Path2DOrString {
    fn from(value: String) -> Self {
        Path2DOrString::String(value)
    }
}

impl From<&str> for Path2DOrString {
    fn from(value: &str) -> Self {
        Path2DOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `OffscreenRenderingContext` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum OffscreenRenderingContext {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "OffscreenCanvasRenderingContext2D")
    )]
    OffscreenCanvasRenderingContext2D(OffscreenCanvasRenderingContext2D),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ImageBitmapRenderingContext"))]
    ImageBitmapRenderingContext(ImageBitmapRenderingContext),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGLRenderingContext"))]
    WebGlRenderingContext(WebGlRenderingContext),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGL2RenderingContext"))]
    WebGl2RenderingContext(WebGl2RenderingContext),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUCanvasContext"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum FileOrStringOrFormData {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "File"))]
    File(File),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "FormData"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum TimerHandler {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    Function(JsFunction),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TrustedScript"))]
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

/// One of the platform's types the union `SanitizerConfigOrSanitizerPresets` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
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
