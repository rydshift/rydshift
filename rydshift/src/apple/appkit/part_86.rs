// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsButton {
    /// `AppKit.NSButton.accessibilityPerformPress()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformPress()"))]
    pub fn accessibility_perform_press(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSButton.validateUserInterfaceItem(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "validateUserInterfaceItem(_:)")
    )]
    pub fn validate_user_interface_item(&self, item: &AnyNsValidatedUserInterfaceItem) -> bool {
        let _ = item;
        match self.absent {}
    }
}

/// `AppKit.NSButton.BezelStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSButton.BezelStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsButtonBezelStyle(pub usize);

impl NsButtonBezelStyle {
    /// `AppKit.NSButton.BezelStyle.automatic`.
    pub const AUTOMATIC: NsButtonBezelStyle = NsButtonBezelStyle(0);

    /// `AppKit.NSButton.BezelStyle.push`.
    pub const PUSH: NsButtonBezelStyle = NsButtonBezelStyle(1);

    /// `AppKit.NSButton.BezelStyle.flexiblePush`.
    pub const FLEXIBLE_PUSH: NsButtonBezelStyle = NsButtonBezelStyle(2);

    /// `AppKit.NSButton.BezelStyle.disclosure`.
    pub const DISCLOSURE: NsButtonBezelStyle = NsButtonBezelStyle(5);

    /// `AppKit.NSButton.BezelStyle.circular`.
    pub const CIRCULAR: NsButtonBezelStyle = NsButtonBezelStyle(7);

    /// `AppKit.NSButton.BezelStyle.helpButton`.
    pub const HELP_BUTTON: NsButtonBezelStyle = NsButtonBezelStyle(9);

    /// `AppKit.NSButton.BezelStyle.smallSquare`.
    pub const SMALL_SQUARE: NsButtonBezelStyle = NsButtonBezelStyle(10);

    /// `AppKit.NSButton.BezelStyle.toolbar`.
    pub const TOOLBAR: NsButtonBezelStyle = NsButtonBezelStyle(11);

    /// `AppKit.NSButton.BezelStyle.accessoryBarAction`.
    pub const ACCESSORY_BAR_ACTION: NsButtonBezelStyle = NsButtonBezelStyle(12);

    /// `AppKit.NSButton.BezelStyle.accessoryBar`.
    pub const ACCESSORY_BAR: NsButtonBezelStyle = NsButtonBezelStyle(13);

    /// `AppKit.NSButton.BezelStyle.pushDisclosure`.
    pub const PUSH_DISCLOSURE: NsButtonBezelStyle = NsButtonBezelStyle(14);

    /// `AppKit.NSButton.BezelStyle.badge`.
    pub const BADGE: NsButtonBezelStyle = NsButtonBezelStyle(15);

    /// `AppKit.NSButton.BezelStyle.glass`.
    pub const GLASS: NsButtonBezelStyle = NsButtonBezelStyle(16);
}

/// `AppKit.NSButton.ButtonType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSButton.ButtonType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsButtonButtonType(pub usize);

impl NsButtonButtonType {
    /// `AppKit.NSButton.ButtonType.momentaryLight`.
    pub const MOMENTARY_LIGHT: NsButtonButtonType = NsButtonButtonType(0);

    /// `AppKit.NSButton.ButtonType.pushOnPushOff`.
    pub const PUSH_ON_PUSH_OFF: NsButtonButtonType = NsButtonButtonType(1);

    /// `AppKit.NSButton.ButtonType.toggle`.
    pub const TOGGLE: NsButtonButtonType = NsButtonButtonType(2);

    /// `AppKit.NSButton.ButtonType.switch`.
    pub const SWITCH: NsButtonButtonType = NsButtonButtonType(3);

    /// `AppKit.NSButton.ButtonType.radio`.
    pub const RADIO: NsButtonButtonType = NsButtonButtonType(4);

    /// `AppKit.NSButton.ButtonType.momentaryChange`.
    pub const MOMENTARY_CHANGE: NsButtonButtonType = NsButtonButtonType(5);

    /// `AppKit.NSButton.ButtonType.onOff`.
    pub const ON_OFF: NsButtonButtonType = NsButtonButtonType(6);

    /// `AppKit.NSButton.ButtonType.momentaryPushIn`.
    pub const MOMENTARY_PUSH_IN: NsButtonButtonType = NsButtonButtonType(7);

    /// `AppKit.NSButton.ButtonType.accelerator`.
    pub const ACCELERATOR: NsButtonButtonType = NsButtonButtonType(8);

    /// `AppKit.NSButton.ButtonType.multiLevelAccelerator`.
    pub const MULTI_LEVEL_ACCELERATOR: NsButtonButtonType = NsButtonButtonType(9);
}

/// `AppKit.NSButtonCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSButtonCell", main_actor)
)]
pub struct NsButtonCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsButtonCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsButtonCell {
    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSButtonCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsButtonCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsButtonCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}
