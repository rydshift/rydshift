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

    /// `AppKit.NSTouchBar.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsTouchBarDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTouchBar.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsTouchBarDelegate>) {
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

/// `any AppKit.NSTouchBarDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSTouchBarDelegate"))]
pub struct AnyNsTouchBarDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTouchBarDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTouchBarDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTouchBarDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTouchBarDelegate {
    /// An object that conforms to `AppKit.NSTouchBarDelegate` by `value`'s impl of `NsTouchBarDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTouchBarDelegate>(main: MainThread, value: T) -> AnyNsTouchBarDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTouchBarDelegate`, which a type conforms to through an adapter: `AnyNsTouchBarDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSTouchBarDelegate"))]
pub trait NsTouchBarDelegate: Sized + 'static {
    /// `AppKit.NSTouchBarDelegate.touchBar(_:makeItemForIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "touchBar(_:makeItemForIdentifier:)")
    )]
    fn touch_bar(
        &self,
        main: MainThread,
        touch_bar: NsTouchBar,
        identifier: NsTouchBarItemIdentifier,
    ) -> Option<NsTouchBarItem> {
        let _ = (touch_bar, identifier);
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
