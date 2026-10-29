// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl MenuControlGroupStyle {
    /// `SwiftUI.MenuControlGroupStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> MenuControlGroupStyle {
        platform.never()
    }

    /// `SwiftUI.MenuControlGroupStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &ControlGroupStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.MenuOrder`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.MenuOrder"))]
pub struct MenuOrder {
    pub(crate) absent: Absent,
}

impl Clone for MenuOrder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl MenuOrder {
    /// `SwiftUI.MenuOrder.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> MenuOrder {
        platform.never()
    }

    /// `SwiftUI.MenuOrder.fixed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fixed"))]
    pub fn fixed(platform: Platform) -> MenuOrder {
        platform.never()
    }

    /// `SwiftUI.MenuOrder.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.MenuOrder.priority`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "priority",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn priority(platform: Platform) -> MenuOrder {
        platform.never()
    }
}

/// `SwiftUI.MenuPickerStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.MenuPickerStyle"))]
pub struct MenuPickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for MenuPickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl MenuPickerStyle {
    /// `SwiftUI.MenuPickerStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> MenuPickerStyle {
        platform.never()
    }
}

/// `SwiftUI.MenuStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.MenuStyleConfiguration")
)]
pub struct MenuStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for MenuStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.MenuStyleConfiguration.Content`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.MenuStyleConfiguration.Content")
)]
pub struct MenuStyleConfigurationContent {
    pub(crate) absent: Absent,
}

impl Clone for MenuStyleConfigurationContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.MenuStyleConfiguration.Content` to `SwiftUI.View`.
impl View for MenuStyleConfigurationContent {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.MenuStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.MenuStyleConfiguration.Label")
)]
pub struct MenuStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for MenuStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.MenuStyleConfiguration.Label` to `SwiftUI.View`.
impl View for MenuStyleConfigurationLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.MeshGradient`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.MeshGradient"))]
pub struct MeshGradient {
    pub(crate) absent: Absent,
}

impl Clone for MeshGradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.MeshGradient` to `SwiftUI.View`.
impl View for MeshGradient {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}
