// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AutomaticHoverEffect {
    /// `SwiftUI.AutomaticHoverEffect.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> AutomaticHoverEffect {
        platform.never()
    }
}

/// `SwiftUI.AutomaticLabeledContentStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AutomaticLabeledContentStyle")
)]
pub struct AutomaticLabeledContentStyle {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticLabeledContentStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AutomaticLabeledContentStyle {
    /// `SwiftUI.AutomaticLabeledContentStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> AutomaticLabeledContentStyle {
        platform.never()
    }
}

/// `SwiftUI.AutomaticMenuBarExtraStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.AutomaticMenuBarExtraStyle",
        available = "macOS 15.0"
    )
)]
pub struct AutomaticMenuBarExtraStyle {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticMenuBarExtraStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AutomaticMenuBarExtraStyle {
    /// `SwiftUI.AutomaticMenuBarExtraStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> AutomaticMenuBarExtraStyle {
        platform.never()
    }
}

/// `SwiftUI.AutomaticNavigationSplitViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AutomaticNavigationSplitViewStyle")
)]
pub struct AutomaticNavigationSplitViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticNavigationSplitViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AutomaticNavigationSplitViewStyle {
    /// `SwiftUI.AutomaticNavigationSplitViewStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> AutomaticNavigationSplitViewStyle {
        main.never()
    }
}

/// `SwiftUI.AutomaticNavigationTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AutomaticNavigationTransition")
)]
pub struct AutomaticNavigationTransition {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticNavigationTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.AutomaticPresentationSizing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AutomaticPresentationSizing")
)]
pub struct AutomaticPresentationSizing {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticPresentationSizing {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AutomaticPresentationSizing {
    /// `SwiftUI.AutomaticPresentationSizing.proposedSize(for:context:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "proposedSize(for:context:)"))]
    pub fn proposed_size(
        &self,
        root: &PresentationSizingRoot,
        context: &PresentationSizingContext,
    ) -> ProposedViewSize {
        let _ = (root, context);
        match self.absent {}
    }
}

/// `SwiftUI.AutomaticTableStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AutomaticTableStyle")
)]
pub struct AutomaticTableStyle {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticTableStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.AutomaticTextEditorStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AutomaticTextEditorStyle")
)]
pub struct AutomaticTextEditorStyle {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticTextEditorStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AutomaticTextEditorStyle {
    /// `SwiftUI.AutomaticTextEditorStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &TextEditorStyleConfiguration,
    ) -> AutomaticTextEditorStyleBody {
        let _ = configuration;
        main.never()
    }

    /// `SwiftUI.AutomaticTextEditorStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> AutomaticTextEditorStyle {
        main.never()
    }
}

/// `SwiftUI.AutomaticTextEditorStyle.Body`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AutomaticTextEditorStyle.Body")
)]
pub struct AutomaticTextEditorStyleBody {
    pub(crate) absent: Absent,
}

impl Clone for AutomaticTextEditorStyleBody {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.Axis`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.Axis"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Axis {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "horizontal"))]
    Horizontal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "vertical"))]
    Vertical,
}

/// `SwiftUICore.Axis.Set`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Axis.Set"))]
pub struct AxisSet {
    pub(crate) absent: Absent,
}

impl Clone for AxisSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
