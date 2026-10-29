// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DisabledTextSelectability {
    /// `SwiftUICore.DisabledTextSelectability.allowsSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allowsSelection"))]
    pub fn allows_selection(platform: Platform) -> bool {
        platform.never()
    }
}

/// `SwiftUI.DisclosureGroupStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DisclosureGroupStyleConfiguration")
)]
pub struct DisclosureGroupStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for DisclosureGroupStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DisclosureGroupStyleConfiguration {
    /// `SwiftUI.DisclosureGroupStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> DisclosureGroupStyleConfigurationLabel {
        match self.absent {}
    }

    /// `SwiftUI.DisclosureGroupStyleConfiguration.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content"))]
    pub fn content(&self) -> DisclosureGroupStyleConfigurationContent {
        match self.absent {}
    }

    /// `SwiftUI.DisclosureGroupStyleConfiguration.isExpanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExpanded"))]
    pub fn is_expanded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.DisclosureGroupStyleConfiguration.isExpanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExpanded", set))]
    pub fn set_is_expanded(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.DisclosureGroupStyleConfiguration.Content`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DisclosureGroupStyleConfiguration.Content")
)]
pub struct DisclosureGroupStyleConfigurationContent {
    pub(crate) absent: Absent,
}

impl Clone for DisclosureGroupStyleConfigurationContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.DisclosureGroupStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DisclosureGroupStyleConfiguration.Label")
)]
pub struct DisclosureGroupStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for DisclosureGroupStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.DismissAction`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DismissAction"))]
pub struct DismissAction {
    pub(crate) absent: Absent,
}

impl Clone for DismissAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DismissAction {
    /// `SwiftUI.DismissAction.callAsFunction()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "callAsFunction()", main_actor)
    )]
    pub fn call_as_function(&self, main: MainThread) {
        main.never()
    }
}

/// `SwiftUI.DismissBehavior`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DismissBehavior"))]
pub struct DismissBehavior {
    pub(crate) absent: Absent,
}

impl Clone for DismissBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DismissBehavior {
    /// `SwiftUI.DismissBehavior.interactive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "interactive"))]
    pub fn interactive(platform: Platform) -> DismissBehavior {
        platform.never()
    }

    /// `SwiftUI.DismissBehavior.destructive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "destructive"))]
    pub fn destructive(platform: Platform) -> DismissBehavior {
        platform.never()
    }
}

/// `SwiftUI.DismissSearchAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DismissSearchAction")
)]
pub struct DismissSearchAction {
    pub(crate) absent: Absent,
}

impl Clone for DismissSearchAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DismissSearchAction {
    /// `SwiftUI.DismissSearchAction.callAsFunction()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "callAsFunction()", main_actor)
    )]
    pub fn call_as_function(&self, main: MainThread) {
        main.never()
    }
}

/// `SwiftUI.DismissWindowAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DismissWindowAction")
)]
pub struct DismissWindowAction {
    pub(crate) absent: Absent,
}

impl Clone for DismissWindowAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DismissWindowAction {
    /// `SwiftUI.DismissWindowAction.callAsFunction()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "callAsFunction()", main_actor)
    )]
    pub fn call_as_function(&self, main: MainThread) {
        main.never()
    }

    /// `SwiftUI.DismissWindowAction.callAsFunction(id:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "callAsFunction(id:)", main_actor)
    )]
    pub fn call_as_function_id(&self, main: MainThread, id: &str) {
        let _ = id;
        main.never()
    }
}

/// `SwiftUI.DisplayProxy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DisplayProxy", available = "macOS 15.0")
)]
pub struct DisplayProxy {
    pub(crate) absent: Absent,
}

impl Clone for DisplayProxy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
