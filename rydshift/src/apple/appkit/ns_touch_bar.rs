// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTouchBar`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTouchBar", main_actor)
)]
pub struct NsTouchBar {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTouchBar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTouchBar {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTouchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTouchBar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTouchBar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTouchBar {
    /// `AppKit.NSTouchBar.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTouchBar {
        main.never()
    }

    /// `AppKit.NSTouchBar.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTouchBar> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTouchBar.customizationAllowedItemIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customizationAllowedItemIdentifiers")
    )]
    pub fn customization_allowed_item_identifiers(&self) -> Vec<NsTouchBarItemIdentifier> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTouchBar.customizationAllowedItemIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customizationAllowedItemIdentifiers", set)
    )]
    pub fn set_customization_allowed_item_identifiers(&self, value: &[&NsTouchBarItemIdentifier]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTouchBar.customizationRequiredItemIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customizationRequiredItemIdentifiers")
    )]
    pub fn customization_required_item_identifiers(&self) -> Vec<NsTouchBarItemIdentifier> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTouchBar.customizationRequiredItemIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customizationRequiredItemIdentifiers", set)
    )]
    pub fn set_customization_required_item_identifiers(&self, value: &[&NsTouchBarItemIdentifier]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTouchBar.defaultItemIdentifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultItemIdentifiers"))]
    pub fn default_item_identifiers(&self) -> Vec<NsTouchBarItemIdentifier> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTouchBar.defaultItemIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "defaultItemIdentifiers", set)
    )]
    pub fn set_default_item_identifiers(&self, value: &[&NsTouchBarItemIdentifier]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTouchBar.itemIdentifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemIdentifiers"))]
    pub fn item_identifiers(&self) -> Vec<NsTouchBarItemIdentifier> {
        match self.absent {}
    }

    /// `AppKit.NSTouchBar.principalItemIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "principalItemIdentifier"))]
    pub fn principal_item_identifier(&self) -> Option<NsTouchBarItemIdentifier> {
        match self.absent {}
    }
}

impl NsTouchBar {
    /// Sets `AppKit.NSTouchBar.principalItemIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "principalItemIdentifier", set)
    )]
    pub fn set_principal_item_identifier(&self, value: Option<&NsTouchBarItemIdentifier>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTouchBar.escapeKeyReplacementItemIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "escapeKeyReplacementItemIdentifier")
    )]
    pub fn escape_key_replacement_item_identifier(&self) -> Option<NsTouchBarItemIdentifier> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTouchBar.escapeKeyReplacementItemIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "escapeKeyReplacementItemIdentifier", set)
    )]
    pub fn set_escape_key_replacement_item_identifier(
        &self,
        value: Option<&NsTouchBarItemIdentifier>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTouchBar.item(forIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(forIdentifier:)"))]
    pub fn item(&self, identifier: &NsTouchBarItemIdentifier) -> Option<NsTouchBarItem> {
        let _ = identifier;
        match self.absent {}
    }

    /// `AppKit.NSTouchBar.isVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVisible"))]
    pub fn is_visible(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTouchBar.isAutomaticCustomizeTouchBarMenuItemEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isAutomaticCustomizeTouchBarMenuItemEnabled")
    )]
    pub fn is_automatic_customize_touch_bar_menu_item_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// Sets `AppKit.NSTouchBar.isAutomaticCustomizeTouchBarMenuItemEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isAutomaticCustomizeTouchBarMenuItemEnabled", set)
    )]
    pub fn set_is_automatic_customize_touch_bar_menu_item_enabled(main: MainThread, value: bool) {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTouchBarItem", main_actor)
)]
pub struct NsTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTouchBarItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
