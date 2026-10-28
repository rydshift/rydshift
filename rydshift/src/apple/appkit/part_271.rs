// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenuSelectionMode {
    /// `AppKit.NSMenu.SelectionMode.automatic`.
    pub const AUTOMATIC: NsMenuSelectionMode = NsMenuSelectionMode(0);

    /// `AppKit.NSMenu.SelectionMode.selectOne`.
    pub const SELECT_ONE: NsMenuSelectionMode = NsMenuSelectionMode(1);

    /// `AppKit.NSMenu.SelectionMode.selectAny`.
    pub const SELECT_ANY: NsMenuSelectionMode = NsMenuSelectionMode(2);
}

/// `AppKit.NSMenuToolbarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSMenuToolbarItem", main_actor)
)]
pub struct NsMenuToolbarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsMenuToolbarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsMenuToolbarItem {
    /// The value as a `AppKit.NSToolbarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_toolbar_item(&self) -> NsToolbarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSMenuToolbarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMenuToolbarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMenuToolbarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMenuToolbarItem {
    /// `AppKit.NSMenuToolbarItem.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu"))]
    pub fn menu(&self) -> NsMenu {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuToolbarItem.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu", set))]
    pub fn set_menu(&self, value: &NsMenu) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuToolbarItem.showsIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsIndicator"))]
    pub fn shows_indicator(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuToolbarItem.showsIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsIndicator", set))]
    pub fn set_shows_indicator(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuToolbarItem.init(itemIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(itemIdentifier:)"))]
    pub fn with_item_identifier(
        main: MainThread,
        item_identifier: &NsToolbarItemIdentifier,
    ) -> NsMenuToolbarItem {
        let _ = item_identifier;
        main.never()
    }

    /// `AppKit.NSMenuToolbarItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsMenuToolbarItem {
        main.never()
    }
}

/// `AppKit.NSMutableFontCollection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSMutableFontCollection")
)]
pub struct NsMutableFontCollection {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableFontCollection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableFontCollection {
    /// The value as a `AppKit.NSFontCollection`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_font_collection(&self) -> NsFontCollection {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSMutableFontCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableFontCollection> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableFontCollection) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMutableFontCollection {
    /// `AppKit.NSMutableFontCollection.init(descriptors:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(descriptors:)"))]
    pub fn with_descriptors(
        platform: Platform,
        query_descriptors: &[&NsFontDescriptor],
    ) -> NsMutableFontCollection {
        let _ = query_descriptors;
        platform.never()
    }

    /// `AppKit.NSMutableFontCollection.withAllAvailableDescriptors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "withAllAvailableDescriptors")
    )]
    pub fn with_all_available_descriptors(platform: Platform) -> NsMutableFontCollection {
        platform.never()
    }

    /// `AppKit.NSMutableFontCollection.init(locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(locale:)"))]
    pub fn with_locale(platform: Platform, locale: &Locale) -> NsMutableFontCollection {
        let _ = locale;
        platform.never()
    }

    /// `AppKit.NSMutableFontCollection.init(name:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:)"))]
    pub fn with_name(
        platform: Platform,
        name: &NsFontCollectionName,
    ) -> Option<NsMutableFontCollection> {
        let _ = name;
        platform.never()
    }

    /// `AppKit.NSMutableFontCollection.init(name:visibility:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:visibility:)"))]
    pub fn with_name_visibility(
        platform: Platform,
        name: &NsFontCollectionName,
        visibility: NsFontCollectionVisibility,
    ) -> Option<NsMutableFontCollection> {
        let _ = (name, visibility);
        platform.never()
    }

    /// `AppKit.NSMutableFontCollection.queryDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "queryDescriptors"))]
    pub fn query_descriptors(&self) -> Option<Vec<NsFontDescriptor>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMutableFontCollection.queryDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "queryDescriptors", set))]
    pub fn set_query_descriptors(&self, value: Option<&[&NsFontDescriptor]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMutableFontCollection.exclusionDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "exclusionDescriptors"))]
    pub fn exclusion_descriptors(&self) -> Option<Vec<NsFontDescriptor>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMutableFontCollection.exclusionDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "exclusionDescriptors", set))]
    pub fn set_exclusion_descriptors(&self, value: Option<&[&NsFontDescriptor]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMutableFontCollection.addQuery(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addQuery(for:)"))]
    pub fn add_query(&self, descriptors: &[&NsFontDescriptor]) {
        let _ = descriptors;
        match self.absent {}
    }
}
