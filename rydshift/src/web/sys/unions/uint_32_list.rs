// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `Uint32List` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum Uint32List {
    Uint32Array(JsValue),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
    GLuintSequence(Vec<u32>),
}

impl From<JsValue> for Uint32List {
    fn from(value: JsValue) -> Self {
        Uint32List::Uint32Array(value)
    }
}

impl From<Vec<u32>> for Uint32List {
    fn from(value: Vec<u32>) -> Self {
        Uint32List::GLuintSequence(value)
    }
}

/// One of the platform's types the union `GpuExtent3D` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum GpuExtent3D {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
    GpuIntegerCoordinateSequence(Vec<u32>),
    GpuExtent3DDict(Box<GpuExtent3DDict>),
}

impl From<Vec<u32>> for GpuExtent3D {
    fn from(value: Vec<u32>) -> Self {
        GpuExtent3D::GpuIntegerCoordinateSequence(value)
    }
}

impl From<GpuExtent3DDict> for GpuExtent3D {
    fn from(value: GpuExtent3DDict) -> Self {
        GpuExtent3D::GpuExtent3DDict(Box::new(value))
    }
}

/// One of the platform's types the union `GpuColor` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum GpuColor {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
    DoubleSequence(Vec<f64>),
    GpuColorDict(Box<GpuColorDict>),
}

impl From<Vec<f64>> for GpuColor {
    fn from(value: Vec<f64>) -> Self {
        GpuColor::DoubleSequence(value)
    }
}

impl From<GpuColorDict> for GpuColor {
    fn from(value: GpuColorDict) -> Self {
        GpuColor::GpuColorDict(Box::new(value))
    }
}

/// One of the platform's types the union `MediaStreamTrackOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum MediaStreamTrackOrString {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaStreamTrack"))]
    MediaStreamTrack(MediaStreamTrack),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
}

impl From<MediaStreamTrack> for MediaStreamTrackOrString {
    fn from(value: MediaStreamTrack) -> Self {
        MediaStreamTrackOrString::MediaStreamTrack(value)
    }
}

impl From<String> for MediaStreamTrackOrString {
    fn from(value: String) -> Self {
        MediaStreamTrackOrString::String(value)
    }
}

impl From<&str> for MediaStreamTrackOrString {
    fn from(value: &str) -> Self {
        MediaStreamTrackOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `WorkerOrWorkerAndParameters` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum WorkerOrWorkerAndParameters {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Worker"))]
    Worker(Worker),
    WorkerAndParameters(Box<WorkerAndParameters>),
}

impl From<Worker> for WorkerOrWorkerAndParameters {
    fn from(value: Worker) -> Self {
        WorkerOrWorkerAndParameters::Worker(value)
    }
}

impl From<WorkerAndParameters> for WorkerOrWorkerAndParameters {
    fn from(value: WorkerAndParameters) -> Self {
        WorkerOrWorkerAndParameters::WorkerAndParameters(Box::new(value))
    }
}

/// One of the platform's types the union `BufferSourceOrBlobOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BufferSourceOrBlobOrString {
    BufferSource(Vec<u8>),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Blob"))]
    Blob(Blob),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
}

impl From<Vec<u8>> for BufferSourceOrBlobOrString {
    fn from(value: Vec<u8>) -> Self {
        BufferSourceOrBlobOrString::BufferSource(value)
    }
}

impl From<Blob> for BufferSourceOrBlobOrString {
    fn from(value: Blob) -> Self {
        BufferSourceOrBlobOrString::Blob(value)
    }
}

impl From<String> for BufferSourceOrBlobOrString {
    fn from(value: String) -> Self {
        BufferSourceOrBlobOrString::String(value)
    }
}

impl From<&str> for BufferSourceOrBlobOrString {
    fn from(value: &str) -> Self {
        BufferSourceOrBlobOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `LineAndPositionSetting` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum LineAndPositionSetting {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    Double(f64),
    AutoKeyword(AutoKeyword),
}

impl From<f64> for LineAndPositionSetting {
    fn from(value: f64) -> Self {
        LineAndPositionSetting::Double(value)
    }
}

impl From<AutoKeyword> for LineAndPositionSetting {
    fn from(value: AutoKeyword) -> Self {
        LineAndPositionSetting::AutoKeyword(value)
    }
}

/// One of the platform's types the union `XrWebGlRenderingContext` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum XrWebGlRenderingContext {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLRenderingContext"))]
    WebGlRenderingContext(WebGlRenderingContext),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGL2RenderingContext"))]
    WebGl2RenderingContext(WebGl2RenderingContext),
}

impl From<WebGlRenderingContext> for XrWebGlRenderingContext {
    fn from(value: WebGlRenderingContext) -> Self {
        XrWebGlRenderingContext::WebGlRenderingContext(value)
    }
}

impl From<WebGl2RenderingContext> for XrWebGlRenderingContext {
    fn from(value: WebGl2RenderingContext) -> Self {
        XrWebGlRenderingContext::WebGl2RenderingContext(value)
    }
}
