// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.FileAttributeType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.FileAttributeType")
)]
pub struct FileAttributeType {
    pub(crate) absent: Absent,
}

impl Clone for FileAttributeType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FileAttributeType {
    /// `Foundation.FileAttributeType.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> FileAttributeType {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.FileAttributeType.typeDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeDirectory"))]
    pub fn type_directory(platform: Platform) -> FileAttributeType {
        platform.never()
    }

    /// `Foundation.FileAttributeType.typeRegular`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeRegular"))]
    pub fn type_regular(platform: Platform) -> FileAttributeType {
        platform.never()
    }

    /// `Foundation.FileAttributeType.typeSymbolicLink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeSymbolicLink"))]
    pub fn type_symbolic_link(platform: Platform) -> FileAttributeType {
        platform.never()
    }

    /// `Foundation.FileAttributeType.typeSocket`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeSocket"))]
    pub fn type_socket(platform: Platform) -> FileAttributeType {
        platform.never()
    }

    /// `Foundation.FileAttributeType.typeCharacterSpecial`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "typeCharacterSpecial")
    )]
    pub fn type_character_special(platform: Platform) -> FileAttributeType {
        platform.never()
    }

    /// `Foundation.FileAttributeType.typeBlockSpecial`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeBlockSpecial"))]
    pub fn type_block_special(platform: Platform) -> FileAttributeType {
        platform.never()
    }

    /// `Foundation.FileAttributeType.typeUnknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeUnknown"))]
    pub fn type_unknown(platform: Platform) -> FileAttributeType {
        platform.never()
    }
}

/// `Foundation.FileHandle`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.FileHandle"))]
pub struct FileHandle {
    pub(crate) absent: Absent,
}

impl Clone for FileHandle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FileHandle {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.FileHandle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<FileHandle> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &FileHandle) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
