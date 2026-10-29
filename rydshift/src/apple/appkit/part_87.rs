// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsButton {
    /// `AppKit.NSButton.keyEquivalentModifierMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalentModifierMask"))]
    pub fn key_equivalent_modifier_mask(&self) -> NsEventModifierFlags {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.keyEquivalentModifierMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "keyEquivalentModifierMask", set)
    )]
    pub fn set_key_equivalent_modifier_mask(&self, value: NsEventModifierFlags) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.performKeyEquivalent(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performKeyEquivalent(with:)"))]
    pub fn perform_key_equivalent(&self, key: &NsEvent) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `AppKit.NSButton.compress(withPrioritizedCompressionOptions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "compress(withPrioritizedCompressionOptions:)")
    )]
    pub fn compress(&self, prioritized_options: &[&NsUserInterfaceCompressionOptions]) {
        let _ = prioritized_options;
        match self.absent {}
    }

    /// `AppKit.NSButton.minimumSize(withPrioritizedCompressionOptions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "minimumSize(withPrioritizedCompressionOptions:)")
    )]
    pub fn minimum_size(
        &self,
        prioritized_options: &[&NsUserInterfaceCompressionOptions],
    ) -> CgSize {
        let _ = prioritized_options;
        match self.absent {}
    }

    /// `AppKit.NSButton.activeCompressionOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activeCompressionOptions"))]
    pub fn active_compression_options(&self) -> NsUserInterfaceCompressionOptions {
        match self.absent {}
    }

    /// `AppKit.NSButton.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsButton {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSButton.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsButton> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSButton.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsButton {
        main.never()
    }

    /// `AppKit.NSButton.accessibilityLabel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel()"))]
    pub fn accessibility_label(&self) -> Option<String> {
        match self.absent {}
    }
}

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
