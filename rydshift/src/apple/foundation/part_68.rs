// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl FileWrapper {
    /// `Foundation.FileWrapper.filename`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filename"))]
    pub fn filename(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.FileWrapper.filename`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filename", set))]
    pub fn set_filename(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.FileWrapper.matchesContents(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "matchesContents(of:)"))]
    pub fn matches_contents(&self, url: &Url) -> bool {
        let _ = url;
        match self.absent {}
    }

    /// `Foundation.FileWrapper.read(from:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "read(from:options:)", throws))]
    pub fn read(&self, url: &Url, options: FileWrapperReadingOptions) -> Result<(), Error> {
        let _ = (url, options);
        match self.absent {}
    }

    /// `Foundation.FileWrapper.write(to:options:originalContentsURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "write(to:options:originalContentsURL:)", throws)
    )]
    pub fn write(
        &self,
        url: &Url,
        options: FileWrapperWritingOptions,
        original_contents_url: Option<&Url>,
    ) -> Result<(), Error> {
        let _ = (url, options, original_contents_url);
        match self.absent {}
    }

    /// `Foundation.FileWrapper.serializedRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "serializedRepresentation"))]
    pub fn serialized_representation(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `Foundation.FileWrapper.addFileWrapper(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addFileWrapper(_:)"))]
    pub fn add_file_wrapper(&self, child: &FileWrapper) -> String {
        let _ = child;
        match self.absent {}
    }

    /// `Foundation.FileWrapper.addRegularFile(withContents:preferredFilename:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addRegularFile(withContents:preferredFilename:)")
    )]
    pub fn add_regular_file(&self, data: &[u8], file_name: &str) -> String {
        let _ = (data, file_name);
        match self.absent {}
    }

    /// `Foundation.FileWrapper.removeFileWrapper(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeFileWrapper(_:)"))]
    pub fn remove_file_wrapper(&self, child: &FileWrapper) {
        let _ = child;
        match self.absent {}
    }

    /// `Foundation.FileWrapper.keyForChildFileWrapper(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "keyForChildFileWrapper(_:)"))]
    pub fn key_for_child_file_wrapper(&self, child: &FileWrapper) -> Option<String> {
        let _ = child;
        match self.absent {}
    }
}

impl FileWrapper {
    /// `Foundation.FileWrapper.regularFileContents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "regularFileContents"))]
    pub fn regular_file_contents(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `Foundation.FileWrapper.symbolicLinkDestinationURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "symbolicLinkDestinationURL")
    )]
    pub fn symbolic_link_destination_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.FileWrapper.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> FileWrapper {
        platform.never()
    }

    /// `Foundation.FileWrapper.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.FileWrapper.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.FileWrapper.ReadingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.FileWrapper.ReadingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileWrapperReadingOptions(pub usize);

impl FileWrapperReadingOptions {
    /// `Foundation.FileWrapper.ReadingOptions.immediate`.
    pub const IMMEDIATE: FileWrapperReadingOptions = FileWrapperReadingOptions(1);

    /// `Foundation.FileWrapper.ReadingOptions.withoutMapping`.
    pub const WITHOUT_MAPPING: FileWrapperReadingOptions = FileWrapperReadingOptions(2);
}

impl std::ops::BitOr for FileWrapperReadingOptions {
    type Output = FileWrapperReadingOptions;

    fn bitor(self, other: FileWrapperReadingOptions) -> FileWrapperReadingOptions {
        FileWrapperReadingOptions(self.0 | other.0)
    }
}

/// `Foundation.FileWrapper.WritingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.FileWrapper.WritingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileWrapperWritingOptions(pub usize);

impl FileWrapperWritingOptions {
    /// `Foundation.FileWrapper.WritingOptions.atomic`.
    pub const ATOMIC: FileWrapperWritingOptions = FileWrapperWritingOptions(1);

    /// `Foundation.FileWrapper.WritingOptions.withNameUpdating`.
    pub const WITH_NAME_UPDATING: FileWrapperWritingOptions = FileWrapperWritingOptions(2);
}

impl std::ops::BitOr for FileWrapperWritingOptions {
    type Output = FileWrapperWritingOptions;

    fn bitor(self, other: FileWrapperWritingOptions) -> FileWrapperWritingOptions {
        FileWrapperWritingOptions(self.0 | other.0)
    }
}

/// `Foundation.FormatStyleCapitalizationContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.FormatStyleCapitalizationContext")
)]
pub struct FormatStyleCapitalizationContext {
    pub(crate) absent: Absent,
}

impl Clone for FormatStyleCapitalizationContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FormatStyleCapitalizationContext {
    /// `Foundation.FormatStyleCapitalizationContext.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> FormatStyleCapitalizationContext {
        platform.never()
    }

    /// `Foundation.FormatStyleCapitalizationContext.standalone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standalone"))]
    pub fn standalone(platform: Platform) -> FormatStyleCapitalizationContext {
        platform.never()
    }

    /// `Foundation.FormatStyleCapitalizationContext.listItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "listItem"))]
    pub fn list_item(platform: Platform) -> FormatStyleCapitalizationContext {
        platform.never()
    }

    /// `Foundation.FormatStyleCapitalizationContext.beginningOfSentence`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "beginningOfSentence")
    )]
    pub fn beginning_of_sentence(platform: Platform) -> FormatStyleCapitalizationContext {
        platform.never()
    }

    /// `Foundation.FormatStyleCapitalizationContext.middleOfSentence`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "middleOfSentence"))]
    pub fn middle_of_sentence(platform: Platform) -> FormatStyleCapitalizationContext {
        platform.never()
    }

    /// `Foundation.FormatStyleCapitalizationContext.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}
