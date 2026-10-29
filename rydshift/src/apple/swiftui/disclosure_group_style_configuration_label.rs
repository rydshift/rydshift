// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// The platform's own conformance of `SwiftUI.DisclosureGroupStyleConfiguration.Label` to `SwiftUI.View`.
impl View for DisclosureGroupStyleConfigurationLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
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

impl DisplayProxy {
    /// `SwiftUI.DisplayProxy.bounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "bounds", available = "macOS 15.0")
    )]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `SwiftUI.DisplayProxy.safeAreaInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "safeAreaInsets", available = "macOS 15.0")
    )]
    pub fn safe_area_insets(&self) -> EdgeInsets {
        match self.absent {}
    }

    /// `SwiftUI.DisplayProxy.visibleRect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "visibleRect", available = "macOS 15.0")
    )]
    pub fn visible_rect(&self) -> CgRect {
        match self.absent {}
    }
}

/// `SwiftUI.Divider`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Divider"))]
pub struct Divider {
    pub(crate) absent: Absent,
}

impl Clone for Divider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Divider` to `SwiftUI.View`.
impl View for Divider {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl Divider {
    /// `SwiftUI.Divider.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Divider {
        platform.never()
    }
}

/// `SwiftUI.DocumentConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DocumentConfiguration")
)]
pub struct DocumentConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for DocumentConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
