// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `AppKit.NSTouchBar.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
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

impl NsTouchBarItem {
    /// `AppKit.NSTouchBarItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSTouchBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTouchBarItem> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTouchBarItem.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> NsTouchBarItemIdentifier {
        match self.absent {}
    }

    /// `AppKit.NSTouchBarItem.visibilityPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibilityPriority"))]
    pub fn visibility_priority(&self) -> NsTouchBarItemPriority {
        match self.absent {}
    }

    /// Sets `AppKit.NSTouchBarItem.visibilityPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibilityPriority", set))]
    pub fn set_visibility_priority(&self, value: &NsTouchBarItemPriority) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTouchBarItem.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// `AppKit.NSTouchBarItem.viewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewController"))]
    pub fn view_controller(&self) -> Option<NsViewController> {
        match self.absent {}
    }

    /// `AppKit.NSTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel"))]
    pub fn customization_label(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSTouchBarItem.isVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVisible"))]
    pub fn is_visible(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTouchBarItem.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSTouchBarItem.Identifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTouchBarItem.Identifier")
)]
pub struct NsTouchBarItemIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for NsTouchBarItemIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
