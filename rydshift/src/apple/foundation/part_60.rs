// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl FileHandle {
    /// `Foundation.FileHandle.readToEnd()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "readToEnd()", throws))]
    pub fn read_to_end(&self) -> Result<Option<Vec<u8>>, Error> {
        match self.absent {}
    }

    /// `Foundation.FileHandle.read(upToCount:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "read(upToCount:)", throws))]
    pub fn read(&self, count: isize) -> Result<Option<Vec<u8>>, Error> {
        let _ = count;
        match self.absent {}
    }

    /// `Foundation.FileHandle.offset()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "offset()", throws))]
    pub fn offset(&self) -> Result<u64, Error> {
        match self.absent {}
    }

    /// `Foundation.FileHandle.seekToEnd()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "seekToEnd()", throws))]
    pub fn seek_to_end(&self) -> Result<u64, Error> {
        match self.absent {}
    }

    /// `Foundation.FileHandle.bytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bytes"))]
    pub fn bytes(&self) -> FileHandleAsyncBytes {
        match self.absent {}
    }

    /// `Foundation.FileHandle.availableData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availableData"))]
    pub fn available_data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `Foundation.FileHandle.init(fileDescriptor:closeOnDealloc:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(fileDescriptor:closeOnDealloc:)")
    )]
    pub fn with_file_descriptor_close_on_dealloc(
        platform: Platform,
        fd: i32,
        closeopt: bool,
    ) -> FileHandle {
        let _ = (fd, closeopt);
        platform.never()
    }

    /// `Foundation.FileHandle.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<FileHandle> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.FileHandle.seek(toOffset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "seek(toOffset:)", throws))]
    pub fn seek(&self, offset: u64) -> Result<(), Error> {
        let _ = offset;
        match self.absent {}
    }

    /// `Foundation.FileHandle.truncate(atOffset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "truncate(atOffset:)", throws))]
    pub fn truncate(&self, offset: u64) -> Result<(), Error> {
        let _ = offset;
        match self.absent {}
    }
}

impl FileHandle {
    /// `Foundation.FileHandle.synchronize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "synchronize()", throws))]
    pub fn synchronize(&self) -> Result<(), Error> {
        match self.absent {}
    }

    /// `Foundation.FileHandle.close()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "close()", throws))]
    pub fn close(&self) -> Result<(), Error> {
        match self.absent {}
    }

    /// `Foundation.FileHandle.standardInput`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standardInput"))]
    pub fn standard_input(platform: Platform) -> FileHandle {
        platform.never()
    }

    /// `Foundation.FileHandle.standardOutput`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standardOutput"))]
    pub fn standard_output(platform: Platform) -> FileHandle {
        platform.never()
    }

    /// `Foundation.FileHandle.standardError`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standardError"))]
    pub fn standard_error(platform: Platform) -> FileHandle {
        platform.never()
    }

    /// `Foundation.FileHandle.nullDevice`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nullDevice"))]
    pub fn null_device(platform: Platform) -> FileHandle {
        platform.never()
    }

    /// `Foundation.FileHandle.init(forReadingAtPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forReadingAtPath:)"))]
    pub fn with_for_reading_at_path(platform: Platform, path: &str) -> Option<FileHandle> {
        let _ = path;
        platform.never()
    }

    /// `Foundation.FileHandle.init(forWritingAtPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forWritingAtPath:)"))]
    pub fn with_for_writing_at_path(platform: Platform, path: &str) -> Option<FileHandle> {
        let _ = path;
        platform.never()
    }

    /// `Foundation.FileHandle.init(forUpdatingAtPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forUpdatingAtPath:)"))]
    pub fn with_for_updating_at_path(platform: Platform, path: &str) -> Option<FileHandle> {
        let _ = path;
        platform.never()
    }

    /// `Foundation.FileHandle.init(forReadingFrom:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forReadingFrom:)", throws))]
    pub fn with_for_reading_from(platform: Platform, url: &Url) -> Result<FileHandle, Error> {
        let _ = url;
        platform.never()
    }
}

impl FileHandle {
    /// `Foundation.FileHandle.init(forWritingTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forWritingTo:)", throws))]
    pub fn with_for_writing_to(platform: Platform, url: &Url) -> Result<FileHandle, Error> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.FileHandle.init(forUpdating:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forUpdating:)", throws))]
    pub fn with_for_updating(platform: Platform, url: &Url) -> Result<FileHandle, Error> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.FileHandle.readInBackgroundAndNotify()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "readInBackgroundAndNotify()"))]
    pub fn read_in_background_and_notify(&self) {
        match self.absent {}
    }

    /// `Foundation.FileHandle.readToEndOfFileInBackgroundAndNotify()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "readToEndOfFileInBackgroundAndNotify()")
    )]
    pub fn read_to_end_of_file_in_background_and_notify(&self) {
        match self.absent {}
    }

    /// `Foundation.FileHandle.acceptConnectionInBackgroundAndNotify()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "acceptConnectionInBackgroundAndNotify()")
    )]
    pub fn accept_connection_in_background_and_notify(&self) {
        match self.absent {}
    }

    /// `Foundation.FileHandle.waitForDataInBackgroundAndNotify()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "waitForDataInBackgroundAndNotify()")
    )]
    pub fn wait_for_data_in_background_and_notify(&self) {
        match self.absent {}
    }

    /// `Foundation.FileHandle.init(fileDescriptor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(fileDescriptor:)"))]
    pub fn with_file_descriptor(platform: Platform, fd: i32) -> FileHandle {
        let _ = fd;
        platform.never()
    }

    /// `Foundation.FileHandle.fileDescriptor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileDescriptor"))]
    pub fn file_descriptor(&self) -> i32 {
        match self.absent {}
    }

    /// `Foundation.FileHandle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> FileHandle {
        platform.never()
    }
}

/// `Foundation.FileHandle.AsyncBytes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.FileHandle.AsyncBytes")
)]
pub struct FileHandleAsyncBytes {
    absent: Absent,
}

impl Clone for FileHandleAsyncBytes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
