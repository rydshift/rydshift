// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.EmptyCommands`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.EmptyCommands"))]
pub struct EmptyCommands {
    pub(crate) absent: Absent,
}

impl Clone for EmptyCommands {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.EmptyCommands` to `SwiftUI.Commands`.
impl Commands for EmptyCommands {
    fn body(&self, main: MainThread) -> impl Commands {
        let _ = self.absent;
        main.never::<SomeCommands>()
    }
}

impl EmptyCommands {
    /// `SwiftUI.EmptyCommands.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EmptyCommands {
        platform.never()
    }
}

/// `SwiftUI.EmptyHoverEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.EmptyHoverEffect",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct EmptyHoverEffect {
    pub(crate) absent: Absent,
}

impl Clone for EmptyHoverEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.EmptyMatchedTransitionSourceConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.EmptyMatchedTransitionSourceConfiguration")
)]
pub struct EmptyMatchedTransitionSourceConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for EmptyMatchedTransitionSourceConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.EmptyModifier`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.EmptyModifier"))]
pub struct EmptyModifier {
    pub(crate) absent: Absent,
}

impl Clone for EmptyModifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EmptyModifier {
    /// `SwiftUI.EmptyModifier.identity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identity"))]
    pub fn identity(platform: Platform) -> EmptyModifier {
        platform.never()
    }

    /// `SwiftUI.EmptyModifier.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EmptyModifier {
        platform.never()
    }
}

/// `SwiftUI.EmptyView`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.EmptyView"))]
pub struct EmptyView {
    pub(crate) absent: Absent,
}

impl Clone for EmptyView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.EmptyView` to `SwiftUI.View`.
impl View for EmptyView {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl EmptyView {
    /// `SwiftUI.EmptyView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EmptyView {
        platform.never()
    }
}

/// `SwiftUI.EmptyVisualEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.EmptyVisualEffect")
)]
pub struct EmptyVisualEffect {
    pub(crate) absent: Absent,
}

impl Clone for EmptyVisualEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EmptyVisualEffect {
    /// `SwiftUI.EmptyVisualEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EmptyVisualEffect {
        platform.never()
    }
}

/// `SwiftUI.EmptyWidgetConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.EmptyWidgetConfiguration")
)]
pub struct EmptyWidgetConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for EmptyWidgetConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.EmptyWidgetConfiguration` to `SwiftUI.WidgetConfiguration`.
impl WidgetConfiguration for EmptyWidgetConfiguration {
    fn body(&self, main: MainThread) -> impl WidgetConfiguration {
        let _ = self.absent;
        main.never::<SomeWidgetConfiguration>()
    }
}

impl EmptyWidgetConfiguration {
    /// `SwiftUI.EmptyWidgetConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EmptyWidgetConfiguration {
        platform.never()
    }
}

/// `SwiftUI.EnabledTextSelectability`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.EnabledTextSelectability")
)]
pub struct EnabledTextSelectability {
    pub(crate) absent: Absent,
}

impl Clone for EnabledTextSelectability {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EnabledTextSelectability {
    /// `SwiftUI.EnabledTextSelectability.allowsSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allowsSelection"))]
    pub fn allows_selection(platform: Platform) -> bool {
        platform.never()
    }
}

/// `SwiftUI.Environment`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Environment"))]
pub struct Environment<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for Environment<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}
