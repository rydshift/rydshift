// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `FormDataEntryValue` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum FormDataEntryValue {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "File"))]
    File(File),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<File> for FormDataEntryValue {
    fn from(value: File) -> Self {
        FormDataEntryValue::File(value)
    }
}

impl From<String> for FormDataEntryValue {
    fn from(value: String) -> Self {
        FormDataEntryValue::String(value)
    }
}

impl From<&str> for FormDataEntryValue {
    fn from(value: &str) -> Self {
        FormDataEntryValue::String(value.to_string())
    }
}

/// One of the platform's types the union `ReportEventType` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum ReportEventType {
    FenceEvent(Box<FenceEvent>),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<FenceEvent> for ReportEventType {
    fn from(value: FenceEvent) -> Self {
        ReportEventType::FenceEvent(Box::new(value))
    }
}

impl From<String> for ReportEventType {
    fn from(value: String) -> Self {
        ReportEventType::String(value)
    }
}

impl From<&str> for ReportEventType {
    fn from(value: &str) -> Self {
        ReportEventType::String(value.to_string())
    }
}

/// One of the platform's types the union `NdefMessageSource` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum NdefMessageSource {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    BufferSource(Vec<u8>),
    NdefMessageInit(Box<NdefMessageInit>),
}

impl From<String> for NdefMessageSource {
    fn from(value: String) -> Self {
        NdefMessageSource::String(value)
    }
}

impl From<&str> for NdefMessageSource {
    fn from(value: &str) -> Self {
        NdefMessageSource::String(value.to_string())
    }
}

impl From<Vec<u8>> for NdefMessageSource {
    fn from(value: Vec<u8>) -> Self {
        NdefMessageSource::BufferSource(value)
    }
}

impl From<NdefMessageInit> for NdefMessageSource {
    fn from(value: NdefMessageInit) -> Self {
        NdefMessageSource::NdefMessageInit(Box::new(value))
    }
}

/// One of the platform's types the union `WorkerOrWorkerAndParameters` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum WorkerOrWorkerAndParameters {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Worker"))]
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

/// One of the platform's types the union `Float32List` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum Float32List {
    Float32Array(JsValue),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    GLfloatSequence(Vec<f32>),
}

impl From<JsValue> for Float32List {
    fn from(value: JsValue) -> Self {
        Float32List::Float32Array(value)
    }
}

impl From<Vec<f32>> for Float32List {
    fn from(value: Vec<f32>) -> Self {
        Float32List::GLfloatSequence(value)
    }
}

/// One of the platform's types the union `TexImageSource` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum TexImageSource {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ImageBitmap"))]
    ImageBitmap(ImageBitmap),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ImageData"))]
    ImageData(ImageData),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLImageElement"))]
    HtmlImageElement(HtmlImageElement),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLCanvasElement"))]
    HtmlCanvasElement(HtmlCanvasElement),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLVideoElement"))]
    HtmlVideoElement(HtmlVideoElement),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "OffscreenCanvas"))]
    OffscreenCanvas(OffscreenCanvas),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "VideoFrame"))]
    VideoFrame(VideoFrame),
}

impl From<ImageBitmap> for TexImageSource {
    fn from(value: ImageBitmap) -> Self {
        TexImageSource::ImageBitmap(value)
    }
}

impl From<ImageData> for TexImageSource {
    fn from(value: ImageData) -> Self {
        TexImageSource::ImageData(value)
    }
}

impl From<HtmlImageElement> for TexImageSource {
    fn from(value: HtmlImageElement) -> Self {
        TexImageSource::HtmlImageElement(value)
    }
}

impl From<HtmlCanvasElement> for TexImageSource {
    fn from(value: HtmlCanvasElement) -> Self {
        TexImageSource::HtmlCanvasElement(value)
    }
}

impl From<HtmlVideoElement> for TexImageSource {
    fn from(value: HtmlVideoElement) -> Self {
        TexImageSource::HtmlVideoElement(value)
    }
}

impl From<OffscreenCanvas> for TexImageSource {
    fn from(value: OffscreenCanvas) -> Self {
        TexImageSource::OffscreenCanvas(value)
    }
}

impl From<VideoFrame> for TexImageSource {
    fn from(value: VideoFrame) -> Self {
        TexImageSource::VideoFrame(value)
    }
}
