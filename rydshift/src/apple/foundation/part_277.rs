// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UrlResourceValues {
        platform.never()
    }

    /// `Foundation.URLResourceValues.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLResourceValues.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.localizedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedName"))]
    pub fn localized_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isRegularFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRegularFile"))]
    pub fn is_regular_file(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDirectory"))]
    pub fn is_directory(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isSymbolicLink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSymbolicLink"))]
    pub fn is_symbolic_link(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isVolume`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVolume"))]
    pub fn is_volume(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isPackage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPackage"))]
    pub fn is_package(&self) -> Option<bool> {
        match self.absent {}
    }

    /// Sets `Foundation.URLResourceValues.isPackage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPackage", set))]
    pub fn set_is_package(&mut self, value: Option<bool>) {
        let _ = value;
        match self.absent {}
    }
}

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
