// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSSharingServicePickerToolbarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSharingServicePickerToolbarItem", main_actor)
)]
pub struct NsSharingServicePickerToolbarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSharingServicePickerToolbarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSharingServicePickerToolbarItem {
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

    /// The value, where `object` is a `AppKit.NSSharingServicePickerToolbarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSharingServicePickerToolbarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSharingServicePickerToolbarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSharingServicePickerToolbarItem {
    /// `AppKit.NSSharingServicePickerToolbarItem.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsSharingServicePickerToolbarItemDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingServicePickerToolbarItem.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsSharingServicePickerToolbarItemDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePickerToolbarItem.init(itemIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(itemIdentifier:)"))]
    pub fn with_item_identifier(
        main: MainThread,
        item_identifier: &NsToolbarItemIdentifier,
    ) -> NsSharingServicePickerToolbarItem {
        let _ = item_identifier;
        main.never()
    }

    /// `AppKit.NSSharingServicePickerToolbarItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSharingServicePickerToolbarItem {
        main.never()
    }
}

/// `any AppKit.NSSharingServicePickerToolbarItemDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSSharingServicePickerToolbarItemDelegate")
)]
pub struct AnyNsSharingServicePickerToolbarItemDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsSharingServicePickerToolbarItemDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsSharingServicePickerToolbarItemDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsSharingServicePickerToolbarItemDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSSharingServicePickerTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSharingServicePickerTouchBarItem", main_actor)
)]
pub struct NsSharingServicePickerTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSharingServicePickerTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSharingServicePickerTouchBarItem {
    /// The value as a `AppKit.NSTouchBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_touch_bar_item(&self) -> NsTouchBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSharingServicePickerTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSharingServicePickerTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSharingServicePickerTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
