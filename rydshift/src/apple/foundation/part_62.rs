// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `Foundation.FileHandle.readInBackgroundAndNotify(forModes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "readInBackgroundAndNotify(forModes:)")
    )]
    pub fn read_in_background_and_notify_for_modes(&self, modes: Option<&[&RunLoopMode]>) {
        let _ = modes;
        match self.absent {}
    }

    /// `Foundation.FileHandle.readInBackgroundAndNotify()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "readInBackgroundAndNotify()"))]
    pub fn read_in_background_and_notify(&self) {
        match self.absent {}
    }

    /// `Foundation.FileHandle.readToEndOfFileInBackgroundAndNotify(forModes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "readToEndOfFileInBackgroundAndNotify(forModes:)")
    )]
    pub fn read_to_end_of_file_in_background_and_notify_for_modes(
        &self,
        modes: Option<&[&RunLoopMode]>,
    ) {
        let _ = modes;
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

    /// `Foundation.FileHandle.acceptConnectionInBackgroundAndNotify(forModes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "acceptConnectionInBackgroundAndNotify(forModes:)")
    )]
    pub fn accept_connection_in_background_and_notify_for_modes(
        &self,
        modes: Option<&[&RunLoopMode]>,
    ) {
        let _ = modes;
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

    /// `Foundation.FileHandle.waitForDataInBackgroundAndNotify(forModes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "waitForDataInBackgroundAndNotify(forModes:)")
    )]
    pub fn wait_for_data_in_background_and_notify_for_modes(&self, modes: Option<&[&RunLoopMode]>) {
        let _ = modes;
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
}

impl FileHandle {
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

    /// `Foundation.FileHandle.readCompletionNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "readCompletionNotification")
    )]
    pub fn read_completion_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.FileHandle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> FileHandle {
        platform.never()
    }

    /// `Foundation.FileHandle.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.FileHandle.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.FileHandle.AsyncBytes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.FileHandle.AsyncBytes")
)]
pub struct FileHandleAsyncBytes {
    pub(crate) absent: Absent,
}

impl Clone for FileHandleAsyncBytes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FileHandleAsyncBytes {
    /// `Foundation.FileHandle.AsyncBytes.makeAsyncIterator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeAsyncIterator()"))]
    pub fn make_async_iterator(&self) -> FileHandleAsyncBytesIterator {
        match self.absent {}
    }
}
