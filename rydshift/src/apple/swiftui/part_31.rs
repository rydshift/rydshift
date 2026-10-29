// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DefaultProgressViewStyle {
    /// `SwiftUI.DefaultProgressViewStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DefaultProgressViewStyle {
        platform.never()
    }

    /// `SwiftUI.DefaultProgressViewStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &ProgressViewStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.DefaultSettingsLinkLabel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.DefaultSettingsLinkLabel",
        available = "macOS 15.0"
    )
)]
pub struct DefaultSettingsLinkLabel {
    pub(crate) absent: Absent,
}

impl Clone for DefaultSettingsLinkLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.DefaultSettingsLinkLabel` to `SwiftUI.View`.
impl View for DefaultSettingsLinkLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.DefaultShareLinkLabel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultShareLinkLabel")
)]
pub struct DefaultShareLinkLabel {
    pub(crate) absent: Absent,
}

impl Clone for DefaultShareLinkLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.DefaultShareLinkLabel` to `SwiftUI.View`.
impl View for DefaultShareLinkLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.DefaultTabLabel`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DefaultTabLabel"))]
pub struct DefaultTabLabel {
    pub(crate) absent: Absent,
}

impl Clone for DefaultTabLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.DefaultTabLabel` to `SwiftUI.View`.
impl View for DefaultTabLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.DefaultTabViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultTabViewStyle")
)]
pub struct DefaultTabViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultTabViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultTabViewStyle {
    /// `SwiftUI.DefaultTabViewStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DefaultTabViewStyle {
        platform.never()
    }
}

/// `SwiftUI.DefaultTextFieldStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultTextFieldStyle")
)]
pub struct DefaultTextFieldStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultTextFieldStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultTextFieldStyle {
    /// `SwiftUI.DefaultTextFieldStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DefaultTextFieldStyle {
        platform.never()
    }
}

/// `SwiftUI.DefaultToggleStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultToggleStyle")
)]
pub struct DefaultToggleStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultToggleStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultToggleStyle {
    /// `SwiftUI.DefaultToggleStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DefaultToggleStyle {
        platform.never()
    }

    /// `SwiftUI.DefaultToggleStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &ToggleStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.DefaultWindowStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultWindowStyle", available = "macOS 15.0")
)]
pub struct DefaultWindowStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultWindowStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultWindowStyle {
    /// `SwiftUI.DefaultWindowStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> DefaultWindowStyle {
        platform.never()
    }
}

/// `SwiftUI.DefaultWindowToolbarStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.DefaultWindowToolbarStyle",
        available = "macOS 15.0"
    )
)]
pub struct DefaultWindowToolbarStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultWindowToolbarStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultWindowToolbarStyle {
    /// `SwiftUI.DefaultWindowToolbarStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> DefaultWindowToolbarStyle {
        platform.never()
    }
}
