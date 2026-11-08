// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `MediaStreamTrackOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum MediaStreamTrackOrString {
    MediaStreamTrack(MediaStreamTrack),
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
    Blob(Blob),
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
    WebGlRenderingContext(WebGlRenderingContext),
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

/// One of the platform's types the union `DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    Document(Document),
    Blob(Blob),
    BufferSource(Vec<u8>),
    FormData(FormData),
    UrlSearchParams(UrlSearchParams),
    String(String),
}

impl From<Document> for DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    fn from(value: Document) -> Self {
        DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString::Document(value)
    }
}

impl From<Blob> for DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    fn from(value: Blob) -> Self {
        DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString::Blob(value)
    }
}

impl From<Vec<u8>> for DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    fn from(value: Vec<u8>) -> Self {
        DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString::BufferSource(value)
    }
}

impl From<FormData> for DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    fn from(value: FormData) -> Self {
        DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString::FormData(value)
    }
}

impl From<UrlSearchParams> for DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    fn from(value: UrlSearchParams) -> Self {
        DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString::UrlSearchParams(value)
    }
}

impl From<String> for DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    fn from(value: String) -> Self {
        DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString::String(value)
    }
}

impl From<&str> for DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    fn from(value: &str) -> Self {
        DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `FormDataEntryValue` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum FormDataEntryValue {
    File(File),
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
