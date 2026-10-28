// What `FileAPI` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Blob`: [MDN](https://developer.mozilla.org/docs/Web/API/Blob).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Blob"))]
pub struct Blob {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Blob {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Blob {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Blob {}

impl Handle for Blob {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Blob {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Blob"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Blob {
    /// `new Blob(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Blob"))]
    pub fn new(scope: &Global) -> Blob {
        match scope.absent {}
    }

    /// `new Blob(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Blob"))]
    pub fn new_with_blob_parts(scope: &Global, blob_parts: &[BlobPart]) -> Blob {
        let _ = blob_parts;
        match scope.absent {}
    }

    /// `new Blob(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Blob"))]
    pub fn new_with_blob_parts_and_options(
        scope: &Global,
        blob_parts: &[BlobPart],
        options: &BlobPropertyBag,
    ) -> Blob {
        let _ = (blob_parts, options);
        match scope.absent {}
    }

    /// `Blob.size`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u64 {
        match self.absent {}
    }

    /// `Blob.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `Blob.slice`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "slice"))]
    pub fn slice(&self) -> Blob {
        match self.absent {}
    }

    /// `Blob.slice`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "slice"))]
    pub fn slice_with_start(&self, start: i64) -> Blob {
        let _ = start;
        match self.absent {}
    }

    /// `Blob.slice`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "slice"))]
    pub fn slice_with_start_and_end(&self, start: i64, end: i64) -> Blob {
        let _ = (start, end);
        match self.absent {}
    }

    /// `Blob.slice`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "slice"))]
    pub fn slice_with_start_and_end_and_content_type(
        &self,
        start: i64,
        end: i64,
        content_type: &str,
    ) -> Blob {
        let _ = (start, end, content_type);
        match self.absent {}
    }

    /// `Blob.stream`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stream"))]
    pub fn stream(&self) -> ReadableStream {
        match self.absent {}
    }
}

impl Blob {
    /// `Blob.text`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "text", throws, promise))]
    pub fn text(&self) -> Promised<Result<String, JsError>> {
        match self.absent {}
    }

    /// `Blob.arrayBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "arrayBuffer", throws, promise))]
    pub fn array_buffer(&self) -> Promised<Result<Vec<u8>, JsError>> {
        match self.absent {}
    }

    /// `Blob.textStream`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Blob.textStream`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "textStream", throws))]
    pub fn text_stream(
        &self,
        feature: crate::web::sys::features::BlobTextStream,
    ) -> Result<ReadableStream, JsError> {
        let _ = feature;
        match self.absent {}
    }

    /// `Blob.bytes`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Blob.bytes`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bytes", throws, promise))]
    pub fn bytes(
        &self,
        feature: crate::web::sys::features::BlobBytes,
    ) -> Promised<Result<Vec<u8>, JsError>> {
        let _ = feature;
        match self.absent {}
    }
}

/// `File`: [MDN](https://developer.mozilla.org/docs/Web/API/File).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "File"))]
pub struct File {
    pub(in crate::web::sys) parent: Blob,
}

impl std::ops::Deref for File {
    type Target = Blob;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Blob {
        &self.parent
    }
}

impl Clone for File {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for File {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for File {}

impl Handle for File {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for File {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "File"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
