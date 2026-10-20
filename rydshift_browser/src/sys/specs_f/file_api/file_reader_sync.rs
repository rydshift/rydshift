// What `FileAPI` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `FileReaderSync`: [MDN](https://developer.mozilla.org/docs/Web/API/FileReaderSync).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "FileReaderSync"))]
pub struct FileReaderSync {
    pub(in crate::sys) absent: Absent,
}

impl Clone for FileReaderSync {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileReaderSync {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileReaderSync {}

impl Handle for FileReaderSync {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileReaderSync {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "FileReaderSync"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FileReaderSync {
    /// `new FileReaderSync(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "FileReaderSync", throws))]
    pub fn new(scope: &WorkerGlobalScope) -> Result<FileReaderSync, JsError> {
        match scope.absent {}
    }

    /// `FileReaderSync.readAsArrayBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "readAsArrayBuffer", throws))]
    pub fn read_as_array_buffer(
        &self,
        blob: &Blob,
    ) -> Result<Vec<u8>, FileReaderSyncReadAsArrayBufferError> {
        let _ = blob;
        match self.absent {}
    }

    /// `FileReaderSync.readAsBinaryString`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FileReaderSync.readAsBinaryString`).
    #[cfg_attr(rydshift, rydshift::host(method = "readAsBinaryString", throws))]
    pub fn read_as_binary_string(
        &self,
        blob: &Blob,
    ) -> Result<String, FileReaderSyncReadAsBinaryStringError> {
        let _ = blob;
        match self.absent {}
    }

    /// `FileReaderSync.readAsText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "readAsText", throws))]
    pub fn read_as_text(&self, blob: &Blob) -> Result<String, FileReaderSyncReadAsTextError> {
        let _ = blob;
        match self.absent {}
    }

    /// `FileReaderSync.readAsText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "readAsText", throws))]
    pub fn read_as_text_with_encoding(
        &self,
        blob: &Blob,
        encoding: &str,
    ) -> Result<String, FileReaderSyncReadAsTextError> {
        let _ = (blob, encoding);
        match self.absent {}
    }

    /// `FileReaderSync.readAsDataURL`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "readAsDataURL", throws))]
    pub fn read_as_data_url(
        &self,
        blob: &Blob,
    ) -> Result<String, FileReaderSyncReadAsDataUrlError> {
        let _ = blob;
        match self.absent {}
    }
}

impl Url {
    /// `URL.createObjectURL`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift::host(static_method = "URL.createObjectURL", throws)
    )]
    pub fn create_object_url(scope: &Global, obj: BlobOrMediaSource) -> Result<String, JsError> {
        let _ = obj;
        match scope.absent {}
    }

    /// `URL.revokeObjectURL`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(static_method = "URL.revokeObjectURL"))]
    pub fn revoke_object_url(scope: &Global, url: &str) {
        let _ = url;
        match scope.absent {}
    }
}

/// The dictionary `BlobPropertyBag`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct BlobPropertyBag {
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "endings"))]
    pub endings: Option<EndingType>,
}

/// The dictionary `FilePropertyBag`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct FilePropertyBag {
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "endings"))]
    pub endings: Option<EndingType>,
    #[cfg_attr(rydshift, rydshift::host(member = "lastModified"))]
    pub last_modified: Option<i64>,
}

/// The enumeration `EndingType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EndingType {
    #[cfg_attr(rydshift, rydshift::host(value = "transparent"))]
    Transparent,
    #[cfg_attr(rydshift, rydshift::host(value = "native"))]
    Native,
}
