// What `fs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl FileSystemSyncAccessHandle {
    /// `FileSystemSyncAccessHandle.read`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "read", throws))]
    pub fn read(&self, buffer: &[u8]) -> Result<u64, FileSystemSyncAccessHandleReadError> {
        let _ = buffer;
        match self.absent {}
    }

    /// `FileSystemSyncAccessHandle.read`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "read", throws))]
    pub fn read_with_options(
        &self,
        buffer: &[u8],
        options: &FileSystemReadWriteOptions,
    ) -> Result<u64, FileSystemSyncAccessHandleReadError> {
        let _ = (buffer, options);
        match self.absent {}
    }

    /// `FileSystemSyncAccessHandle.write`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "write", throws))]
    pub fn write(&self, buffer: &[u8]) -> Result<u64, FileSystemSyncAccessHandleWriteError> {
        let _ = buffer;
        match self.absent {}
    }

    /// `FileSystemSyncAccessHandle.write`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "write", throws))]
    pub fn write_with_options(
        &self,
        buffer: &[u8],
        options: &FileSystemReadWriteOptions,
    ) -> Result<u64, FileSystemSyncAccessHandleWriteError> {
        let _ = (buffer, options);
        match self.absent {}
    }

    /// `FileSystemSyncAccessHandle.truncate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "truncate", throws))]
    pub fn truncate(&self, new_size: u64) -> Result<(), FileSystemSyncAccessHandleTruncateError> {
        let _ = new_size;
        match self.absent {}
    }

    /// `FileSystemSyncAccessHandle.getSize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getSize", throws))]
    pub fn get_size(&self) -> Result<u64, InvalidStateError> {
        match self.absent {}
    }

    /// `FileSystemSyncAccessHandle.flush`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "flush", throws))]
    pub fn flush(&self) -> Result<(), InvalidStateError> {
        match self.absent {}
    }

    /// `FileSystemSyncAccessHandle.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }
}

impl StorageManager {
    /// `StorageManager.getDirectory`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getDirectory", throws, promise))]
    pub fn get_directory(&self) -> Promised<Result<FileSystemDirectoryHandle, JsError>> {
        match self.absent {}
    }
}

/// The enumeration `FileSystemHandleKind`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FileSystemHandleKind {
    #[cfg_attr(rydshift, rydshift::host(value = "file"))]
    File,
    #[cfg_attr(rydshift, rydshift::host(value = "directory"))]
    Directory,
}

/// The dictionary `FileSystemCreateWritableOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct FileSystemCreateWritableOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "keepExistingData"))]
    pub keep_existing_data: Option<bool>,
}

/// The dictionary `FileSystemGetFileOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct FileSystemGetFileOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "create"))]
    pub create: Option<bool>,
}

/// The dictionary `FileSystemGetDirectoryOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct FileSystemGetDirectoryOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "create"))]
    pub create: Option<bool>,
}

/// The dictionary `FileSystemRemoveOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct FileSystemRemoveOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "recursive"))]
    pub recursive: Option<bool>,
}

/// The dictionary `WriteParams`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct WriteParams {
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: WriteCommandType,
    #[cfg_attr(rydshift, rydshift::host(member = "size"))]
    pub size: Option<Option<u64>>,
    #[cfg_attr(rydshift, rydshift::host(member = "position"))]
    pub position: Option<Option<u64>>,
    #[cfg_attr(rydshift, rydshift::host(member = "data"))]
    pub data: Option<Option<BufferSourceOrBlobOrString>>,
}

/// The dictionary `FileSystemReadWriteOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct FileSystemReadWriteOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "at"))]
    pub at: Option<u64>,
}

/// The enumeration `WriteCommandType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WriteCommandType {
    #[cfg_attr(rydshift, rydshift::host(value = "write"))]
    Write,
    #[cfg_attr(rydshift, rydshift::host(value = "seek"))]
    Seek,
    #[cfg_attr(rydshift, rydshift::host(value = "truncate"))]
    Truncate,
}
