// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ToggleStyleConfiguration {
    /// `SwiftUI.ToggleStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> ToggleStyleConfigurationLabel {
        match self.absent {}
    }

    /// `SwiftUI.ToggleStyleConfiguration.isOn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOn"))]
    pub fn is_on(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.ToggleStyleConfiguration.isOn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOn", set))]
    pub fn set_is_on(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ToggleStyleConfiguration.isMixed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMixed"))]
    pub fn is_mixed(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.ToggleStyleConfiguration.isMixed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMixed", set))]
    pub fn set_is_mixed(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.ToggleStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ToggleStyleConfiguration.Label")
)]
pub struct ToggleStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for ToggleStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.ToolbarCommands`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ToolbarCommands"))]
pub struct ToolbarCommands {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarCommands {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ToolbarCommands {
    /// `SwiftUI.ToolbarCommands.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ToolbarCommands {
        platform.never()
    }
}

/// `SwiftUI.ToolbarContentBuilder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ToolbarContentBuilder")
)]
pub struct ToolbarContentBuilder {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarContentBuilder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.ToolbarCustomizationBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ToolbarCustomizationBehavior")
)]
pub struct ToolbarCustomizationBehavior {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarCustomizationBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ToolbarCustomizationBehavior {
    /// `SwiftUI.ToolbarCustomizationBehavior.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> ToolbarCustomizationBehavior {
        platform.never()
    }

    /// `SwiftUI.ToolbarCustomizationBehavior.reorderable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "reorderable"))]
    pub fn reorderable(platform: Platform) -> ToolbarCustomizationBehavior {
        platform.never()
    }

    /// `SwiftUI.ToolbarCustomizationBehavior.disabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disabled"))]
    pub fn disabled(platform: Platform) -> ToolbarCustomizationBehavior {
        platform.never()
    }
}

/// `SwiftUI.ToolbarCustomizationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ToolbarCustomizationOptions")
)]
pub struct ToolbarCustomizationOptions {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarCustomizationOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ToolbarCustomizationOptions {
    /// `SwiftUI.ToolbarCustomizationOptions.alwaysAvailable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alwaysAvailable"))]
    pub fn always_available(platform: Platform) -> ToolbarCustomizationOptions {
        platform.never()
    }

    /// `SwiftUI.ToolbarCustomizationOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// Sets `SwiftUI.ToolbarCustomizationOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue", set))]
    pub fn set_raw_value(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ToolbarCustomizationOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> ToolbarCustomizationOptions {
        let _ = raw_value;
        platform.never()
    }
}

/// `SwiftUI.ToolbarDefaultItemKind`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ToolbarDefaultItemKind")
)]
pub struct ToolbarDefaultItemKind {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarDefaultItemKind {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ToolbarDefaultItemKind {
    /// `SwiftUI.ToolbarDefaultItemKind.sidebarToggle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sidebarToggle"))]
    pub fn sidebar_toggle(platform: Platform) -> ToolbarDefaultItemKind {
        platform.never()
    }

    /// `SwiftUI.ToolbarDefaultItemKind.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title"))]
    pub fn title(platform: Platform) -> ToolbarDefaultItemKind {
        platform.never()
    }

    /// `SwiftUI.ToolbarDefaultItemKind.search`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "search",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn search(platform: Platform, since: Since26_0) -> ToolbarDefaultItemKind {
        let _ = since;
        platform.never()
    }
}
