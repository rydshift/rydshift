// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiKeyCommand {
    /// `UIKit.UIKeyCommand.input`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "input"))]
    pub fn input(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIKeyCommand.modifierFlags`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifierFlags"))]
    pub fn modifier_flags(&self) -> UiKeyModifierFlags {
        match self.absent {}
    }

    /// `UIKit.UIKeyCommand.attributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributes"))]
    pub fn attributes(&self) -> UiMenuElementAttributes {
        match self.absent {}
    }

    /// Sets `UIKit.UIKeyCommand.attributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributes", set))]
    pub fn set_attributes(&self, value: UiMenuElementAttributes) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIKeyCommand.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> UiMenuElementState {
        match self.absent {}
    }

    /// Sets `UIKit.UIKeyCommand.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state", set))]
    pub fn set_state(&self, value: UiMenuElementState) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIKeyCommand.alternates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternates"))]
    pub fn alternates(&self) -> Vec<UiCommandAlternate> {
        match self.absent {}
    }

    /// `UIKit.UIKeyCommand.wantsPriorityOverSystemBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "wantsPriorityOverSystemBehavior")
    )]
    pub fn wants_priority_over_system_behavior(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIKeyCommand.wantsPriorityOverSystemBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "wantsPriorityOverSystemBehavior", set)
    )]
    pub fn set_wants_priority_over_system_behavior(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIKeyCommand.allowsAutomaticLocalization`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsAutomaticLocalization")
    )]
    pub fn allows_automatic_localization(&self) -> bool {
        match self.absent {}
    }
}

impl UiKeyCommand {
    /// Sets `UIKit.UIKeyCommand.allowsAutomaticLocalization`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsAutomaticLocalization", set)
    )]
    pub fn set_allows_automatic_localization(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIKeyCommand.allowsAutomaticMirroring`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsAutomaticMirroring"))]
    pub fn allows_automatic_mirroring(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIKeyCommand.allowsAutomaticMirroring`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsAutomaticMirroring", set)
    )]
    pub fn set_allows_automatic_mirroring(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `any UIKit.UIKeyInput`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIKeyInput", main_actor)
)]
pub struct AnyUiKeyInput {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiKeyInput {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiKeyInput {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiKeyInput) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIKeyModifierFlags`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIKeyModifierFlags", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiKeyModifierFlags(pub isize);

impl std::ops::BitOr for UiKeyModifierFlags {
    type Output = UiKeyModifierFlags;

    fn bitor(self, other: UiKeyModifierFlags) -> UiKeyModifierFlags {
        UiKeyModifierFlags(self.0 | other.0)
    }
}

impl UiKeyModifierFlags {
    /// `UIKit.UIKeyModifierFlags.alphaShift`.
    pub const ALPHA_SHIFT: UiKeyModifierFlags = UiKeyModifierFlags(65536);

    /// `UIKit.UIKeyModifierFlags.shift`.
    pub const SHIFT: UiKeyModifierFlags = UiKeyModifierFlags(131072);

    /// `UIKit.UIKeyModifierFlags.control`.
    pub const CONTROL: UiKeyModifierFlags = UiKeyModifierFlags(262144);

    /// `UIKit.UIKeyModifierFlags.alternate`.
    pub const ALTERNATE: UiKeyModifierFlags = UiKeyModifierFlags(524288);

    /// `UIKit.UIKeyModifierFlags.command`.
    pub const COMMAND: UiKeyModifierFlags = UiKeyModifierFlags(1048576);

    /// `UIKit.UIKeyModifierFlags.numericPad`.
    pub const NUMERIC_PAD: UiKeyModifierFlags = UiKeyModifierFlags(2097152);
}

/// `UIKit.UIKeyboardAppearance`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIKeyboardAppearance"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiKeyboardAppearance(pub isize);

impl UiKeyboardAppearance {
    /// `UIKit.UIKeyboardAppearance.default`.
    pub const DEFAULT: UiKeyboardAppearance = UiKeyboardAppearance(0);

    /// `UIKit.UIKeyboardAppearance.dark`.
    pub const DARK: UiKeyboardAppearance = UiKeyboardAppearance(1);

    /// `UIKit.UIKeyboardAppearance.light`.
    pub const LIGHT: UiKeyboardAppearance = UiKeyboardAppearance(2);
}

/// `UIKit.UIKeyboardHIDUsage`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIKeyboardHIDUsage"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiKeyboardHidUsage(pub isize);
