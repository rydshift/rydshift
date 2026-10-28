// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFontCollection {
    /// `AppKit.NSFontCollection.init(descriptors:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(descriptors:)"))]
    pub fn with_descriptors(
        platform: Platform,
        query_descriptors: &[&NsFontDescriptor],
    ) -> NsFontCollection {
        let _ = query_descriptors;
        platform.never()
    }

    /// `AppKit.NSFontCollection.withAllAvailableDescriptors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "withAllAvailableDescriptors")
    )]
    pub fn with_all_available_descriptors(platform: Platform) -> NsFontCollection {
        platform.never()
    }

    /// `AppKit.NSFontCollection.init(locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(locale:)"))]
    pub fn with_locale(platform: Platform, locale: &Locale) -> Option<NsFontCollection> {
        let _ = locale;
        platform.never()
    }

    /// `AppKit.NSFontCollection.show(_:withName:visibility:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "show(_:withName:visibility:)", throws)
    )]
    pub fn show(
        platform: Platform,
        collection: &NsFontCollection,
        name: &NsFontCollectionName,
        visibility: &NsFontCollectionVisibility,
    ) -> Result<(), Error> {
        let _ = (collection, name, visibility);
        platform.never()
    }

    /// `AppKit.NSFontCollection.hide(withName:visibility:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "hide(withName:visibility:)", throws)
    )]
    pub fn hide(
        platform: Platform,
        name: &NsFontCollectionName,
        visibility: &NsFontCollectionVisibility,
    ) -> Result<(), Error> {
        let _ = (name, visibility);
        platform.never()
    }

    /// `AppKit.NSFontCollection.rename(fromName:visibility:toName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "rename(fromName:visibility:toName:)", throws)
    )]
    pub fn rename(
        platform: Platform,
        old_name: &NsFontCollectionName,
        visibility: &NsFontCollectionVisibility,
        new_name: &NsFontCollectionName,
    ) -> Result<(), Error> {
        let _ = (old_name, visibility, new_name);
        platform.never()
    }

    /// `AppKit.NSFontCollection.allFontCollectionNames`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allFontCollectionNames")
    )]
    pub fn all_font_collection_names(platform: Platform) -> Vec<NsFontCollectionName> {
        platform.never()
    }

    /// `AppKit.NSFontCollection.init(name:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:)"))]
    pub fn with_name(platform: Platform, name: &NsFontCollectionName) -> Option<NsFontCollection> {
        let _ = name;
        platform.never()
    }

    /// `AppKit.NSFontCollection.init(name:visibility:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:visibility:)"))]
    pub fn with_name_visibility(
        platform: Platform,
        name: &NsFontCollectionName,
        visibility: &NsFontCollectionVisibility,
    ) -> Option<NsFontCollection> {
        let _ = (name, visibility);
        platform.never()
    }

    /// `AppKit.NSFontCollection.queryDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "queryDescriptors"))]
    pub fn query_descriptors(&self) -> Option<Vec<NsFontDescriptor>> {
        match self.absent {}
    }
}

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
