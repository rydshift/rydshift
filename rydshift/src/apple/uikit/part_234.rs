// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiKeyCommand {
    /// `UIKit.UIKeyCommand.f2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f2", nonisolated))]
    pub fn f2(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.f3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f3", nonisolated))]
    pub fn f3(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.f4`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f4", nonisolated))]
    pub fn f4(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.f5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f5", nonisolated))]
    pub fn f5(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.f6`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f6", nonisolated))]
    pub fn f6(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.f7`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f7", nonisolated))]
    pub fn f7(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.f8`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f8", nonisolated))]
    pub fn f8(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.f9`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f9", nonisolated))]
    pub fn f9(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.f10`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f10", nonisolated))]
    pub fn f10(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.f11`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f11", nonisolated))]
    pub fn f11(platform: Platform) -> String {
        platform.never()
    }
}

impl UiKeyCommand {
    /// `UIKit.UIKeyCommand.f12`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f12", nonisolated))]
    pub fn f12(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.inputDelete`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inputDelete", nonisolated)
    )]
    pub fn input_delete(platform: Platform) -> String {
        platform.never()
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
