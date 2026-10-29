// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.isApplication`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isApplication"))]
    pub fn is_application(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.applicationIsScriptable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "applicationIsScriptable", available = "macOS 15.0")
    )]
    pub fn application_is_scriptable(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isSystemImmutable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSystemImmutable"))]
    pub fn is_system_immutable(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isUserImmutable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUserImmutable"))]
    pub fn is_user_immutable(&self) -> Option<bool> {
        match self.absent {}
    }

    /// Sets `Foundation.URLResourceValues.isUserImmutable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUserImmutable", set))]
    pub fn set_is_user_immutable(&mut self, value: Option<bool>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> Option<bool> {
        match self.absent {}
    }

    /// Sets `Foundation.URLResourceValues.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&mut self, value: Option<bool>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.hasHiddenExtension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasHiddenExtension"))]
    pub fn has_hidden_extension(&self) -> Option<bool> {
        match self.absent {}
    }

    /// Sets `Foundation.URLResourceValues.hasHiddenExtension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasHiddenExtension", set))]
    pub fn set_has_hidden_extension(&mut self, value: Option<bool>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.creationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "creationDate"))]
    pub fn creation_date(&self) -> Option<Date> {
        match self.absent {}
    }
}

impl UrlResourceValues {
    /// Sets `Foundation.URLResourceValues.creationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "creationDate", set))]
    pub fn set_creation_date(&mut self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.contentAccessDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentAccessDate"))]
    pub fn content_access_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `Foundation.URLResourceValues.contentAccessDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentAccessDate", set))]
    pub fn set_content_access_date(&mut self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.contentModificationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentModificationDate"))]
    pub fn content_modification_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `Foundation.URLResourceValues.contentModificationDate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentModificationDate", set)
    )]
    pub fn set_content_modification_date(&mut self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.attributeModificationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributeModificationDate"))]
    pub fn attribute_modification_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.linkCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "linkCount"))]
    pub fn link_count(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.parentDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parentDirectory"))]
    pub fn parent_directory(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volume`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volume"))]
    pub fn volume(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.localizedTypeDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedTypeDescription"))]
    pub fn localized_type_description(&self) -> Option<String> {
        match self.absent {}
    }
}

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.labelNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "labelNumber"))]
    pub fn label_number(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.URLResourceValues.labelNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "labelNumber", set))]
    pub fn set_label_number(&mut self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.localizedLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedLabel"))]
    pub fn localized_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.fileIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileIdentifier"))]
    pub fn file_identifier(&self) -> Option<u64> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.fileContentIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileContentIdentifier"))]
    pub fn file_content_identifier(&self) -> Option<i64> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.preferredIOBlockSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredIOBlockSize"))]
    pub fn preferred_io_block_size(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isReadable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isReadable"))]
    pub fn is_readable(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isWritable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isWritable"))]
    pub fn is_writable(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isExecutable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExecutable"))]
    pub fn is_executable(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.fileSecurity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileSecurity"))]
    pub fn file_security(&self) -> Option<NsFileSecurity> {
        match self.absent {}
    }
}
