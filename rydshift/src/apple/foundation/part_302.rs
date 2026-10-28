// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlResource {
    /// `Foundation.URLResource.bundle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bundle"))]
    pub fn bundle(&self) -> Bundle {
        match self.absent {}
    }

    /// `Foundation.URLResource.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URLResource.subdirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subdirectory"))]
    pub fn subdirectory(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResource.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.URLResource.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResource.init(name:subdirectory:locale:bundle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(name:subdirectory:locale:bundle:)")
    )]
    pub fn with_name_subdirectory_locale_bundle(
        platform: Platform,
        name: &str,
        subdirectory: Option<&str>,
        locale: &Locale,
        bundle: &Bundle,
    ) -> UrlResource {
        let _ = (name, subdirectory, locale, bundle);
        platform.never()
    }

    /// `Foundation.URLResource.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.URLResourceKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URLResourceKey")
)]
pub struct UrlResourceKey {
    pub(crate) absent: Absent,
}

impl Clone for UrlResourceKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlResourceKey {
    /// `Foundation.URLResourceKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UrlResourceKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.URLResourceKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UrlResourceKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.URLResourceKey.keysOfUnsetValuesKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keysOfUnsetValuesKey")
    )]
    pub fn keys_of_unset_values_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.nameKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nameKey"))]
    pub fn name_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.localizedNameKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "localizedNameKey"))]
    pub fn localized_name_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.isRegularFileKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isRegularFileKey"))]
    pub fn is_regular_file_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.isDirectoryKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isDirectoryKey"))]
    pub fn is_directory_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.isSymbolicLinkKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isSymbolicLinkKey"))]
    pub fn is_symbolic_link_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.isVolumeKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isVolumeKey"))]
    pub fn is_volume_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.isPackageKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isPackageKey"))]
    pub fn is_package_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }
}

impl UrlResourceKey {
    /// `Foundation.URLResourceKey.isApplicationKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isApplicationKey"))]
    pub fn is_application_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.applicationIsScriptableKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "applicationIsScriptableKey",
            available = "macOS 15.0"
        )
    )]
    pub fn application_is_scriptable_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.isSystemImmutableKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isSystemImmutableKey")
    )]
    pub fn is_system_immutable_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.isUserImmutableKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isUserImmutableKey"))]
    pub fn is_user_immutable_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.isHiddenKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isHiddenKey"))]
    pub fn is_hidden_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.hasHiddenExtensionKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hasHiddenExtensionKey")
    )]
    pub fn has_hidden_extension_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.creationDateKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "creationDateKey"))]
    pub fn creation_date_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.contentAccessDateKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "contentAccessDateKey")
    )]
    pub fn content_access_date_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.contentModificationDateKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "contentModificationDateKey")
    )]
    pub fn content_modification_date_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.attributeModificationDateKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "attributeModificationDateKey")
    )]
    pub fn attribute_modification_date_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }
}
