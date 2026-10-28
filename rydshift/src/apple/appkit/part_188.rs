// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFontCollection {
    /// `AppKit.NSFontCollection.exclusionDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "exclusionDescriptors"))]
    pub fn exclusion_descriptors(&self) -> Option<Vec<NsFontDescriptor>> {
        match self.absent {}
    }

    /// `AppKit.NSFontCollection.matchingDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "matchingDescriptors"))]
    pub fn matching_descriptors(&self) -> Option<Vec<NsFontDescriptor>> {
        match self.absent {}
    }

    /// `AppKit.NSFontCollection.matchingDescriptors(forFamily:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "matchingDescriptors(forFamily:)")
    )]
    pub fn matching_descriptors_for_family(&self, family: &str) -> Option<Vec<NsFontDescriptor>> {
        let _ = family;
        match self.absent {}
    }

    /// `AppKit.NSFontCollection.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsFontCollection> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSFontCollection.didChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeNotification")
    )]
    pub fn did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSFontCollection.actionUserInfoKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "actionUserInfoKey"))]
    pub fn action_user_info_key(platform: Platform) -> NsFontCollectionUserInfoKey {
        platform.never()
    }

    /// `AppKit.NSFontCollection.nameUserInfoKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nameUserInfoKey"))]
    pub fn name_user_info_key(platform: Platform) -> NsFontCollectionUserInfoKey {
        platform.never()
    }

    /// `AppKit.NSFontCollection.oldNameUserInfoKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "oldNameUserInfoKey"))]
    pub fn old_name_user_info_key(platform: Platform) -> NsFontCollectionUserInfoKey {
        platform.never()
    }

    /// `AppKit.NSFontCollection.visibilityUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "visibilityUserInfoKey")
    )]
    pub fn visibility_user_info_key(platform: Platform) -> NsFontCollectionUserInfoKey {
        platform.never()
    }

    /// `AppKit.NSFontCollection.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFontCollection {
        platform.never()
    }
}

impl NsFontCollection {
    /// `AppKit.NSFontCollection.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSFontCollection.ActionTypeKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFontCollection.ActionTypeKey")
)]
pub struct NsFontCollectionActionTypeKey {
    pub(crate) absent: Absent,
}

impl Clone for NsFontCollectionActionTypeKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontCollectionActionTypeKey {
    /// `AppKit.NSFontCollection.ActionTypeKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsFontCollectionActionTypeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFontCollection.ActionTypeKey.shown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shown"))]
    pub fn shown(platform: Platform) -> NsFontCollectionActionTypeKey {
        platform.never()
    }

    /// `AppKit.NSFontCollection.ActionTypeKey.hidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hidden"))]
    pub fn hidden(platform: Platform) -> NsFontCollectionActionTypeKey {
        platform.never()
    }

    /// `AppKit.NSFontCollection.ActionTypeKey.renamed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "renamed"))]
    pub fn renamed(platform: Platform) -> NsFontCollectionActionTypeKey {
        platform.never()
    }
}

/// `AppKit.NSFontCollectionMatchingOptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFontCollectionMatchingOptionKey")
)]
pub struct NsFontCollectionMatchingOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsFontCollectionMatchingOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontCollectionMatchingOptionKey {
    /// `AppKit.NSFontCollectionMatchingOptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsFontCollectionMatchingOptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFontCollectionMatchingOptionKey.includeDisabledFontsOption`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "includeDisabledFontsOption")
    )]
    pub fn include_disabled_fonts_option(platform: Platform) -> NsFontCollectionMatchingOptionKey {
        platform.never()
    }

    /// `AppKit.NSFontCollectionMatchingOptionKey.removeDuplicatesOption`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "removeDuplicatesOption")
    )]
    pub fn remove_duplicates_option(platform: Platform) -> NsFontCollectionMatchingOptionKey {
        platform.never()
    }

    /// `AppKit.NSFontCollectionMatchingOptionKey.disallowAutoActivationOption`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disallowAutoActivationOption")
    )]
    pub fn disallow_auto_activation_option(
        platform: Platform,
    ) -> NsFontCollectionMatchingOptionKey {
        platform.never()
    }
}

/// `AppKit.NSFontCollection.Name`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFontCollection.Name")
)]
pub struct NsFontCollectionName {
    pub(crate) absent: Absent,
}

impl Clone for NsFontCollectionName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
