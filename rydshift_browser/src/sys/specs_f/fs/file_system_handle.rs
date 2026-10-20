// What `fs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `FileSystemHandle`: [MDN](https://developer.mozilla.org/docs/Web/API/FileSystemHandle).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "FileSystemHandle"))]
pub struct FileSystemHandle {
    pub(in crate::sys) absent: Absent,
}

impl Clone for FileSystemHandle {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileSystemHandle {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileSystemHandle {}

impl Handle for FileSystemHandle {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileSystemHandle {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "FileSystemHandle"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FileSystemHandle {
    /// `FileSystemHandle.kind`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "kind"))]
    pub fn kind(&self) -> FileSystemHandleKind {
        match self.absent {}
    }

    /// `FileSystemHandle.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `FileSystemHandle.isSameEntry`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isSameEntry", promise))]
    pub fn is_same_entry(&self, other: &FileSystemHandle) -> Promised<bool> {
        let _ = other;
        match self.absent {}
    }
}

/// `FileSystemFileHandle`: [MDN](https://developer.mozilla.org/docs/Web/API/FileSystemFileHandle).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "FileSystemFileHandle"))]
pub struct FileSystemFileHandle {
    pub(in crate::sys) parent: FileSystemHandle,
}

impl std::ops::Deref for FileSystemFileHandle {
    type Target = FileSystemHandle;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &FileSystemHandle {
        &self.parent
    }
}

impl Clone for FileSystemFileHandle {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileSystemFileHandle {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileSystemFileHandle {}

impl Handle for FileSystemFileHandle {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileSystemFileHandle {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "FileSystemFileHandle"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FileSystemFileHandle {
    /// `FileSystemFileHandle.getFile`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getFile", throws, promise))]
    pub fn get_file(&self) -> Promised<Result<File, JsError>> {
        match self.absent {}
    }

    /// `FileSystemFileHandle.createWritable`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FileSystemFileHandle.createWritable`).
    #[cfg_attr(rydshift, rydshift::host(method = "createWritable", throws, promise))]
    pub fn create_writable(
        &self,
        feature: crate::features::FileSystemFileHandleCreateWritable,
    ) -> Promised<Result<FileSystemWritableFileStream, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `FileSystemFileHandle.createWritable`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FileSystemFileHandle.createWritable`).
    #[cfg_attr(rydshift, rydshift::host(method = "createWritable", throws, promise))]
    pub fn create_writable_with_options(
        &self,
        feature: crate::features::FileSystemFileHandleCreateWritable,
        options: &FileSystemCreateWritableOptions,
    ) -> Promised<Result<FileSystemWritableFileStream, JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }
}

/// `FileSystemDirectoryHandle`: [MDN](https://developer.mozilla.org/docs/Web/API/FileSystemDirectoryHandle).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "FileSystemDirectoryHandle"))]
pub struct FileSystemDirectoryHandle {
    pub(in crate::sys) parent: FileSystemHandle,
}

impl std::ops::Deref for FileSystemDirectoryHandle {
    type Target = FileSystemHandle;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &FileSystemHandle {
        &self.parent
    }
}

impl Clone for FileSystemDirectoryHandle {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileSystemDirectoryHandle {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileSystemDirectoryHandle {}

impl Handle for FileSystemDirectoryHandle {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileSystemDirectoryHandle {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "FileSystemDirectoryHandle"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
