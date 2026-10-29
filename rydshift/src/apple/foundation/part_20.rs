// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl FileWrapper {
    /// `Foundation.FileWrapper.init(regularFileWithContents:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(regularFileWithContents:)")
    )]
    pub fn with_regular_file_with_contents(platform: Platform, contents: &[u8]) -> FileWrapper {
        let _ = contents;
        platform.never()
    }

    /// `Foundation.FileWrapper.init(symbolicLinkWithDestinationURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(symbolicLinkWithDestinationURL:)")
    )]
    pub fn with_symbolic_link_with_destination_url(platform: Platform, url: &Url) -> FileWrapper {
        let _ = url;
        platform.never()
    }

    /// `Foundation.FileWrapper.init(serializedRepresentation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(serializedRepresentation:)")
    )]
    pub fn with_serialized_representation(
        platform: Platform,
        serialize_representation: &[u8],
    ) -> Option<FileWrapper> {
        let _ = serialize_representation;
        platform.never()
    }

    /// `Foundation.FileWrapper.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<FileWrapper> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.FileWrapper.isDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDirectory"))]
    pub fn is_directory(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.FileWrapper.isRegularFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRegularFile"))]
    pub fn is_regular_file(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.FileWrapper.isSymbolicLink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSymbolicLink"))]
    pub fn is_symbolic_link(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.FileWrapper.preferredFilename`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredFilename"))]
    pub fn preferred_filename(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.FileWrapper.preferredFilename`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredFilename", set))]
    pub fn set_preferred_filename(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.FileWrapper.filename`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filename"))]
    pub fn filename(&self) -> Option<String> {
        match self.absent {}
    }
}

impl FileWrapper {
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
}

impl FileWrapper {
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

/// `Foundation.Formatter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Formatter"))]
pub struct Formatter {
    pub(crate) absent: Absent,
}

impl Clone for Formatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Formatter {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Formatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Formatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Formatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}
