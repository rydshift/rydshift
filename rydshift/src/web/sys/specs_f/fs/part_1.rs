// What `fs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl FileSystemDirectoryHandle {
    /// `FileSystemDirectoryHandle.getFileHandle`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getFileHandle", throws, promise)
    )]
    pub fn get_file_handle(&self, name: &str) -> Promised<Result<FileSystemFileHandle, JsError>> {
        let _ = name;
        match self.absent {}
    }

    /// `FileSystemDirectoryHandle.getFileHandle`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getFileHandle", throws, promise)
    )]
    pub fn get_file_handle_with_options(
        &self,
        name: &str,
        options: &FileSystemGetFileOptions,
    ) -> Promised<Result<FileSystemFileHandle, JsError>> {
        let _ = (name, options);
        match self.absent {}
    }

    /// `FileSystemDirectoryHandle.getDirectoryHandle`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getDirectoryHandle", throws, promise)
    )]
    pub fn get_directory_handle(
        &self,
        name: &str,
    ) -> Promised<Result<FileSystemDirectoryHandle, JsError>> {
        let _ = name;
        match self.absent {}
    }

    /// `FileSystemDirectoryHandle.getDirectoryHandle`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getDirectoryHandle", throws, promise)
    )]
    pub fn get_directory_handle_with_options(
        &self,
        name: &str,
        options: &FileSystemGetDirectoryOptions,
    ) -> Promised<Result<FileSystemDirectoryHandle, JsError>> {
        let _ = (name, options);
        match self.absent {}
    }

    /// `FileSystemDirectoryHandle.removeEntry`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeEntry", throws, promise))]
    pub fn remove_entry(&self, name: &str) -> Promised<Result<(), JsError>> {
        let _ = name;
        match self.absent {}
    }

    /// `FileSystemDirectoryHandle.removeEntry`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeEntry", throws, promise))]
    pub fn remove_entry_with_options(
        &self,
        name: &str,
        options: &FileSystemRemoveOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (name, options);
        match self.absent {}
    }

    /// `FileSystemDirectoryHandle.resolve`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "resolve", throws, promise))]
    pub fn resolve(
        &self,
        possible_descendant: &FileSystemHandle,
    ) -> Promised<Result<Option<Vec<String>>, JsError>> {
        let _ = possible_descendant;
        match self.absent {}
    }
}

/// `FileSystemWritableFileStream`: [MDN](https://developer.mozilla.org/docs/Web/API/FileSystemWritableFileStream).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FileSystemWritableFileStream`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "FileSystemWritableFileStream")
)]
pub struct FileSystemWritableFileStream {
    pub(in crate::web::sys) parent: WritableStream,
}

impl std::ops::Deref for FileSystemWritableFileStream {
    type Target = WritableStream;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WritableStream {
        &self.parent
    }
}

impl Clone for FileSystemWritableFileStream {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileSystemWritableFileStream {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileSystemWritableFileStream {}

impl Handle for FileSystemWritableFileStream {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileSystemWritableFileStream {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "FileSystemWritableFileStream")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FileSystemWritableFileStream {
    /// `FileSystemWritableFileStream.write`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FileSystemWritableFileStream.write`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "write", throws, promise))]
    pub fn write(&self, data: FileSystemWriteChunkType) -> Promised<Result<(), JsError>> {
        let _ = data;
        match self.absent {}
    }

    /// `FileSystemWritableFileStream.seek`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FileSystemWritableFileStream.seek`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "seek", throws, promise))]
    pub fn seek(&self, position: u64) -> Promised<Result<(), JsError>> {
        let _ = position;
        match self.absent {}
    }

    /// `FileSystemWritableFileStream.truncate`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FileSystemWritableFileStream.truncate`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "truncate", throws, promise))]
    pub fn truncate(&self, size: u64) -> Promised<Result<(), JsError>> {
        let _ = size;
        match self.absent {}
    }
}

/// `FileSystemSyncAccessHandle`: [MDN](https://developer.mozilla.org/docs/Web/API/FileSystemSyncAccessHandle).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FileSystemSyncAccessHandle"))]
pub struct FileSystemSyncAccessHandle {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for FileSystemSyncAccessHandle {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileSystemSyncAccessHandle {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileSystemSyncAccessHandle {}

impl Handle for FileSystemSyncAccessHandle {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileSystemSyncAccessHandle {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "FileSystemSyncAccessHandle")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
