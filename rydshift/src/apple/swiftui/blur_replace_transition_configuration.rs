// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.BlurReplaceTransition.Configuration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BlurReplaceTransition.Configuration")
)]
pub struct BlurReplaceTransitionConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for BlurReplaceTransitionConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BlurReplaceTransitionConfiguration {
    /// `SwiftUI.BlurReplaceTransition.Configuration.downUp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "downUp", main_actor))]
    pub fn down_up(main: MainThread) -> BlurReplaceTransitionConfiguration {
        main.never()
    }

    /// `SwiftUI.BlurReplaceTransition.Configuration.upUp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "upUp", main_actor))]
    pub fn up_up(main: MainThread) -> BlurReplaceTransitionConfiguration {
        main.never()
    }
}

/// `SwiftUI.BorderedButtonStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BorderedButtonStyle")
)]
pub struct BorderedButtonStyle {
    pub(crate) absent: Absent,
}

impl Clone for BorderedButtonStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BorderedButtonStyle {
    /// `SwiftUI.BorderedButtonStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> BorderedButtonStyle {
        platform.never()
    }

    /// `SwiftUI.BorderedButtonStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &PrimitiveButtonStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.BorderedListStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BorderedListStyle", available = "macOS 15.0")
)]
pub struct BorderedListStyle {
    pub(crate) absent: Absent,
}

impl Clone for BorderedListStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BorderedListStyle {
    /// `SwiftUI.BorderedListStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> BorderedListStyle {
        platform.never()
    }
}

/// `SwiftUI.BorderedProminentButtonStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BorderedProminentButtonStyle")
)]
pub struct BorderedProminentButtonStyle {
    pub(crate) absent: Absent,
}

impl Clone for BorderedProminentButtonStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BorderedProminentButtonStyle {
    /// `SwiftUI.BorderedProminentButtonStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> BorderedProminentButtonStyle {
        platform.never()
    }

    /// `SwiftUI.BorderedProminentButtonStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &PrimitiveButtonStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.BorderedTableStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BorderedTableStyle", available = "macOS 15.0")
)]
pub struct BorderedTableStyle {
    pub(crate) absent: Absent,
}

impl Clone for BorderedTableStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BorderedTableStyle {
    /// `SwiftUI.BorderedTableStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> BorderedTableStyle {
        platform.never()
    }

    /// `SwiftUI.BorderedTableStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "makeBody(configuration:)",
            main_actor,
            available = "macOS 15.0"
        )
    )]
    pub fn make_body(&self, main: MainThread, configuration: &TableStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.BorderlessButtonStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BorderlessButtonStyle")
)]
pub struct BorderlessButtonStyle {
    pub(crate) absent: Absent,
}

impl Clone for BorderlessButtonStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BorderlessButtonStyle {
    /// `SwiftUI.BorderlessButtonStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> BorderlessButtonStyle {
        platform.never()
    }

    /// `SwiftUI.BorderlessButtonStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &PrimitiveButtonStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.Button`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Button"))]
pub struct Button<Label: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
}

impl<Label: View> Clone for Button<Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.label;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Button` to `SwiftUI.View`.
impl<Label: View> View for Button<Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label);
        main.never::<SomeView>()
    }
}
