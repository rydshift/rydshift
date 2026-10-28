// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDictionary {
    /// `Foundation.NSDictionary.makeIterator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeIterator()"))]
    pub fn make_iterator(&self) -> NsDictionaryIterator {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.underestimatedCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "underestimatedCount"))]
    pub fn underestimated_count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.init(dictionary:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(dictionary:)"))]
    pub fn with_dictionary(platform: Platform, other_dictionary: &NsDictionary) -> NsDictionary {
        let _ = other_dictionary;
        platform.never()
    }

    /// `Foundation.NSDictionary.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.keyEnumerator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "keyEnumerator()"))]
    pub fn key_enumerator(&self) -> NsEnumerator {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDictionary {
        platform.never()
    }

    /// `Foundation.NSDictionary.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsDictionary> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSDictionary.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.descriptionInStringsFileFormat`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "descriptionInStringsFileFormat")
    )]
    pub fn description_in_strings_file_format(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.description(withLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "description(withLocale:)"))]
    pub fn description_with_locale(&self, locale: Option<&NsObject>) -> String {
        let _ = locale;
        match self.absent {}
    }
}

impl NsDictionary {
    /// `Foundation.NSDictionary.description(withLocale:indent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "description(withLocale:indent:)")
    )]
    pub fn description_with_locale_indent(
        &self,
        locale: Option<&NsObject>,
        level: isize,
    ) -> String {
        let _ = (locale, level);
        match self.absent {}
    }

    /// `Foundation.NSDictionary.objectEnumerator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "objectEnumerator()"))]
    pub fn object_enumerator(&self) -> NsEnumerator {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.write(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(to:)", throws))]
    pub fn write(&self, url: &Url) -> Result<(), Error> {
        let _ = url;
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileSize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileSize()"))]
    pub fn file_size(&self) -> u64 {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileModificationDate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileModificationDate()"))]
    pub fn file_modification_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileType()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileType()"))]
    pub fn file_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.filePosixPermissions()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "filePosixPermissions()"))]
    pub fn file_posix_permissions(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileOwnerAccountName()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileOwnerAccountName()"))]
    pub fn file_owner_account_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileGroupOwnerAccountName()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileGroupOwnerAccountName()"))]
    pub fn file_group_owner_account_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileSystemNumber()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileSystemNumber()"))]
    pub fn file_system_number(&self) -> isize {
        match self.absent {}
    }
}

impl NsDictionary {
    /// `Foundation.NSDictionary.fileSystemFileNumber()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileSystemFileNumber()"))]
    pub fn file_system_file_number(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileExtensionHidden()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileExtensionHidden()"))]
    pub fn file_extension_hidden(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileIsImmutable()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileIsImmutable()"))]
    pub fn file_is_immutable(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileIsAppendOnly()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileIsAppendOnly()"))]
    pub fn file_is_append_only(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileCreationDate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileCreationDate()"))]
    pub fn file_creation_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileOwnerAccountID()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileOwnerAccountID()"))]
    pub fn file_owner_account_id(&self) -> Option<NsNumber> {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileGroupOwnerAccountID()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileGroupOwnerAccountID()"))]
    pub fn file_group_owner_account_id(&self) -> Option<NsNumber> {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSDictionary.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSDictionary.Iterator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSDictionary.Iterator")
)]
pub struct NsDictionaryIterator {
    pub(crate) absent: Absent,
}

impl Clone for NsDictionaryIterator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDictionaryIterator {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDictionaryIterator) -> bool {
        let _ = other;
        match self.absent {}
    }
}
