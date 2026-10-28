// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTouch`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTouch"))]
pub struct NsTouch {
    pub(crate) absent: Absent,
}

impl Clone for NsTouch {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTouch {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTouch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTouch> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTouch) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTouch {
    /// `AppKit.NSTouch.phase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "phase"))]
    pub fn phase(&self) -> NsTouchPhase {
        match self.absent {}
    }

    /// `AppKit.NSTouch.normalizedPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "normalizedPosition"))]
    pub fn normalized_position(&self) -> CgPoint {
        match self.absent {}
    }

    /// `AppKit.NSTouch.isResting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isResting"))]
    pub fn is_resting(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTouch.deviceSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "deviceSize"))]
    pub fn device_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSTouch.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> NsTouchTouchType {
        match self.absent {}
    }

    /// `AppKit.NSTouch.location(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "location(in:)"))]
    pub fn location(&self, view: Option<&NsView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSTouch.previousLocation(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "previousLocation(in:)"))]
    pub fn previous_location(&self, view: Option<&NsView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSTouch.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTouch {
        platform.never()
    }
}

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
