// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsFontCollectionName {
    /// `AppKit.NSFontCollection.Name.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsFontCollectionName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFontCollection.Name.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsFontCollectionName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFontCollection.Name.allFonts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allFonts"))]
    pub fn all_fonts(platform: Platform) -> NsFontCollectionName {
        platform.never()
    }

    /// `AppKit.NSFontCollection.Name.user`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "user"))]
    pub fn user(platform: Platform) -> NsFontCollectionName {
        platform.never()
    }

    /// `AppKit.NSFontCollection.Name.favorites`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "favorites"))]
    pub fn favorites(platform: Platform) -> NsFontCollectionName {
        platform.never()
    }

    /// `AppKit.NSFontCollection.Name.recentlyUsed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "recentlyUsed"))]
    pub fn recently_used(platform: Platform) -> NsFontCollectionName {
        platform.never()
    }
}

/// `AppKit.NSFontCollectionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFontCollectionOptions")
)]
pub struct NsFontCollectionOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsFontCollectionOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontCollectionOptions {
    /// `AppKit.NSFontCollectionOptions.applicationOnlyMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationOnlyMask")
    )]
    pub fn application_only_mask(platform: Platform) -> NsFontCollectionOptions {
        platform.never()
    }
}

/// `AppKit.NSFontCollection.UserInfoKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFontCollection.UserInfoKey")
)]
pub struct NsFontCollectionUserInfoKey {
    pub(crate) absent: Absent,
}

impl Clone for NsFontCollectionUserInfoKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontCollectionUserInfoKey {
    /// `AppKit.NSFontCollection.UserInfoKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsFontCollectionUserInfoKey {
        let _ = raw_value;
        platform.never()
    }
}

/// `AppKit.NSFontCollection.Visibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFontCollection.Visibility")
)]
pub struct NsFontCollectionVisibility {
    pub(crate) absent: Absent,
}

impl Clone for NsFontCollectionVisibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontCollectionVisibility {
    /// `AppKit.NSFontCollection.Visibility.process`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "process"))]
    pub fn process(platform: Platform) -> NsFontCollectionVisibility {
        platform.never()
    }

    /// `AppKit.NSFontCollection.Visibility.user`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "user"))]
    pub fn user(platform: Platform) -> NsFontCollectionVisibility {
        platform.never()
    }

    /// `AppKit.NSFontCollection.Visibility.computer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "computer"))]
    pub fn computer(platform: Platform) -> NsFontCollectionVisibility {
        platform.never()
    }
}
