// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiKeyCommand {
    /// `UIKit.UIKeyCommand.f12`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f12"))]
    pub fn f12(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputDelete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputDelete"))]
    pub fn input_delete(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiKeyCommand {
        main.never()
    }

    /// `UIKit.UIKeyCommand.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiKeyCommand> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIKeyCommand.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UIKeyCommand.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIKeyCommand.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIKeyCommand.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIKeyCommand.discoverabilityTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "discoverabilityTitle"))]
    pub fn discoverability_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIKeyCommand.discoverabilityTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "discoverabilityTitle", set))]
    pub fn set_discoverability_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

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
    pub fn set_attributes(&self, value: &UiMenuElementAttributes) {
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

/// `UIKit.UIKeyModifierFlags`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIKeyModifierFlags"))]
pub struct UiKeyModifierFlags {
    pub(crate) absent: Absent,
}

impl Clone for UiKeyModifierFlags {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiKeyModifierFlags {
    /// `UIKit.UIKeyModifierFlags.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> UiKeyModifierFlags {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIKeyModifierFlags.alphaShift`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alphaShift"))]
    pub fn alpha_shift(platform: Platform) -> UiKeyModifierFlags {
        platform.never()
    }

    /// `UIKit.UIKeyModifierFlags.shift`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shift"))]
    pub fn shift(platform: Platform) -> UiKeyModifierFlags {
        platform.never()
    }

    /// `UIKit.UIKeyModifierFlags.control`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "control"))]
    pub fn control(platform: Platform) -> UiKeyModifierFlags {
        platform.never()
    }

    /// `UIKit.UIKeyModifierFlags.alternate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alternate"))]
    pub fn alternate(platform: Platform) -> UiKeyModifierFlags {
        platform.never()
    }

    /// `UIKit.UIKeyModifierFlags.command`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "command"))]
    pub fn command(platform: Platform) -> UiKeyModifierFlags {
        platform.never()
    }

    /// `UIKit.UIKeyModifierFlags.numericPad`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "numericPad"))]
    pub fn numeric_pad(platform: Platform) -> UiKeyModifierFlags {
        platform.never()
    }
}
