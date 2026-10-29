// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyNsFontChanging {
    /// An object that conforms to `AppKit.NSFontChanging` by `value`'s impl of `NsFontChanging`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsFontChanging>(main: MainThread, value: T) -> AnyNsFontChanging {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSFontChanging`, which a type conforms to through an adapter: `AnyNsFontChanging::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSFontChanging"))]
pub trait NsFontChanging: Sized + 'static {
    /// `AppKit.NSFontChanging.changeFont(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "changeFont(_:)"))]
    fn change_font(&self, main: MainThread, sender: Option<NsFontManager>) {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSFontChanging.validModesForFontPanel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "validModesForFontPanel(_:)")
    )]
    fn valid_modes_for_font_panel(
        &self,
        main: MainThread,
        font_panel: NsFontPanel,
    ) -> NsFontPanelModeMask {
        let _ = font_panel;
        main.never()
    }
}

/// `AppKit.NSFontCollection`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSFontCollection"))]
pub struct NsFontCollection {
    pub(crate) absent: Absent,
}

impl Clone for NsFontCollection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontCollection {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSFontCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFontCollection> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFontCollection) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
        visibility: NsFontCollectionVisibility,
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
        visibility: NsFontCollectionVisibility,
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
        visibility: NsFontCollectionVisibility,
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
        visibility: NsFontCollectionVisibility,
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
