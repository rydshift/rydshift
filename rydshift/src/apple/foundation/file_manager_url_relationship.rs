// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.FileManager.URLRelationship`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.FileManager.URLRelationship")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileManagerUrlRelationship(pub isize);

impl FileManagerUrlRelationship {
    /// `Foundation.FileManager.URLRelationship.contains`.
    pub const CONTAINS: FileManagerUrlRelationship = FileManagerUrlRelationship(0);

    /// `Foundation.FileManager.URLRelationship.same`.
    pub const SAME: FileManagerUrlRelationship = FileManagerUrlRelationship(1);

    /// `Foundation.FileManager.URLRelationship.other`.
    pub const OTHER: FileManagerUrlRelationship = FileManagerUrlRelationship(2);
}

/// `Foundation.FileManager.VolumeEnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.FileManager.VolumeEnumerationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileManagerVolumeEnumerationOptions(pub usize);

impl FileManagerVolumeEnumerationOptions {
    /// `Foundation.FileManager.VolumeEnumerationOptions.skipHiddenVolumes`.
    pub const SKIP_HIDDEN_VOLUMES: FileManagerVolumeEnumerationOptions =
        FileManagerVolumeEnumerationOptions(2);

    /// `Foundation.FileManager.VolumeEnumerationOptions.produceFileReferenceURLs`.
    pub const PRODUCE_FILE_REFERENCE_UR_LS: FileManagerVolumeEnumerationOptions =
        FileManagerVolumeEnumerationOptions(4);
}

impl std::ops::BitOr for FileManagerVolumeEnumerationOptions {
    type Output = FileManagerVolumeEnumerationOptions;

    fn bitor(
        self,
        other: FileManagerVolumeEnumerationOptions,
    ) -> FileManagerVolumeEnumerationOptions {
        FileManagerVolumeEnumerationOptions(self.0 | other.0)
    }
}

/// `Foundation.FileProtectionType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.FileProtectionType")
)]
pub struct FileProtectionType {
    pub(crate) absent: Absent,
}

impl Clone for FileProtectionType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FileProtectionType {
    /// `Foundation.FileProtectionType.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> FileProtectionType {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.FileProtectionType.none`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "none"))]
    pub fn none(platform: Platform) -> FileProtectionType {
        platform.never()
    }

    /// `Foundation.FileProtectionType.complete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "complete"))]
    pub fn complete(platform: Platform) -> FileProtectionType {
        platform.never()
    }

    /// `Foundation.FileProtectionType.completeUnlessOpen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "completeUnlessOpen"))]
    pub fn complete_unless_open(platform: Platform) -> FileProtectionType {
        platform.never()
    }

    /// `Foundation.FileProtectionType.completeUntilFirstUserAuthentication`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "completeUntilFirstUserAuthentication")
    )]
    pub fn complete_until_first_user_authentication(platform: Platform) -> FileProtectionType {
        platform.never()
    }

    /// `Foundation.FileProtectionType.completeWhenUserInactive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "completeWhenUserInactive",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn complete_when_user_inactive(platform: Platform) -> FileProtectionType {
        platform.never()
    }
}

/// `Foundation.FileWrapper`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.FileWrapper"))]
pub struct FileWrapper {
    pub(crate) absent: Absent,
}

impl Clone for FileWrapper {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FileWrapper {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.FileWrapper`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<FileWrapper> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &FileWrapper) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl FileWrapper {
    /// `Foundation.FileWrapper.init(url:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:options:)", throws))]
    pub fn with_url_options(
        platform: Platform,
        url: &Url,
        options: FileWrapperReadingOptions,
    ) -> Result<FileWrapper, Error> {
        let _ = (url, options);
        platform.never()
    }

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
}
