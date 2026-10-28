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

impl NsSharingServicePickerTouchBarItem {
    /// `AppKit.NSSharingServicePickerTouchBarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingServicePickerTouchBarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePickerTouchBarItem.buttonTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonTitle"))]
    pub fn button_title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingServicePickerTouchBarItem.buttonTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonTitle", set))]
    pub fn set_button_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePickerTouchBarItem.buttonImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonImage"))]
    pub fn button_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingServicePickerTouchBarItem.buttonImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonImage", set))]
    pub fn set_button_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePickerTouchBarItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsSharingServicePickerTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSSharingServicePickerTouchBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<NsSharingServicePickerTouchBarItem> {
        let _ = coder;
        main.never()
    }
}

/// `AppKit.NSSharingService.SharingContentScope`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSharingService.SharingContentScope")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSharingServiceSharingContentScope {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "item"))]
    Item,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "partial"))]
    Partial,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "full"))]
    Full,
}
